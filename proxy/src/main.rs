mod cli;
mod context;
mod error;
#[macro_use]
mod packet;
mod stage;
mod util;

use std::io;
use std::sync::Arc;

use clap::Parser as _;
use crypto_stream::{
    AsyncCryptoReader,
    AsyncCryptoWriter,
};
use key_exchange::KeyExchange;
use packet_io::Packet;
use tokio::net::tcp::{
    OwnedReadHalf,
    OwnedWriteHalf,
};
use tokio::net::{
    TcpListener,
    TcpStream,
};
use tokio::select;
use tracing::{
    Instrument as _,
    debug,
    error,
    info,
    info_span,
    trace,
};
use tracing_subscriber::EnvFilter;

use crate::cli::Cli;
use crate::context::{
    ConnectionContext,
    ConnectionStage,
    PlayerContext,
    ProxyContext,
};
use crate::error::{
    Error,
    Result,
};
use crate::util::generate_verify_token;

type PacketDuplex =
    packet_io::PacketDuplex<AsyncCryptoReader<OwnedReadHalf>, AsyncCryptoWriter<OwnedWriteHalf>>;

trait PacketDuplexExt {
    fn from_stream(stream: TcpStream) -> Self;
    fn enable_encryption(
        &mut self,
        shared_secret: &[u8; 16],
    );
}

impl PacketDuplexExt for PacketDuplex {
    fn from_stream(stream: TcpStream) -> Self {
        let (read, write) = stream.into_split();
        let reader = AsyncCryptoReader::new(read);
        let writer = AsyncCryptoWriter::new(write);
        Self::new(reader, writer)
    }

    fn enable_encryption(
        &mut self,
        shared_secret: &[u8; 16],
    ) {
        self.reader
            .get_mut()
            .enable_encryption(shared_secret, shared_secret);
        self.writer
            .get_mut()
            .enable_encryption(shared_secret, shared_secret);
    }
}

#[tokio::main]
async fn main() {
    init_tracing();

    let args = Cli::parse();

    let proxy_host = "0.0.0.0";
    let proxy_port = args.proxy_port;
    let proxy_addr = format!("{proxy_host}:{proxy_port}");

    let server_host = args.server_host;
    let server_port = args.server_port;
    let server_addr = format!("{server_host}:{server_port}");

    let rsa = KeyExchange::generate().expect("Failed to generate RSA keypair");
    let verify_token = generate_verify_token();

    let proxy_context = ProxyContext {
        server_host,
        server_port,
        server_addr,
        rsa,
        verify_token,
    };
    let proxy_context = Arc::new(proxy_context);

    let listener = TcpListener::bind(proxy_addr)
        .await
        .expect("Failed to bind to proxy address");

    while let Ok((client, client_addr)) = listener.accept().await {
        let proxy_context = Arc::clone(&proxy_context);

        tokio::spawn(async move {
            let connection_span = info_span!(
                "connection",
                client.addr = %client_addr,
            );

            async move {
                info!("Accepted client connection");

                let server = match TcpStream::connect(&proxy_context.server_addr).await {
                    Ok(server) => server,
                    Err(err) => {
                        error!("Failed to connect to server: {}", err);
                        return;
                    }
                };

                if let Err(err) = client.set_nodelay(true) {
                    error!("Failed to set nodelay on client: {}", err);
                    return;
                }

                if let Err(err) = server.set_nodelay(true) {
                    error!("Failed to set nodelay on server: {}", err);
                    return;
                }

                let mut connection_context = ConnectionContext {
                    client: PacketDuplex::from_stream(client),
                    server: PacketDuplex::from_stream(server),
                    stage: ConnectionStage::Handshake,
                };

                let mut player_context = PlayerContext {
                    name: None,
                    online_uuid: None,
                    offline_uuid: None,
                    properties: None,
                };

                handle_connection(&proxy_context, &mut connection_context, &mut player_context)
                    .await;

                info!("Closed connection for client");
            }
            .instrument(connection_span)
            .await;
        });
    }
}

fn init_tracing() {
    let env_filter = EnvFilter::builder()
        .with_default_directive("proxy=info".parse().expect("malformed directive"))
        .from_env_lossy();

    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_target(true)
        .with_ansi(true)
        .init();
}

async fn handle_connection(
    proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    player_context: &mut PlayerContext,
) {
    loop {
        select! {
            result = conn_context.client.read_packet() => {
                let packet = match result {
                    Ok((packet, _)) => packet,
                    Err(err) if err.kind() == io::ErrorKind::UnexpectedEof => {
                        debug!("Stream closed");
                        break;
                    }
                    Err(err) => {
                        error!("Unexpected error: {err:?}");
                        break;
                    }
                };
                trace!("Serverbound: {packet:?}");

                if let Err(err) =
                    handle_serverbound_packet(proxy_context, conn_context, player_context, &packet)
                        .await
                {
                    error!("Error handling serverbound packet: {err}");
                    break;
                }
            },
            result = conn_context.server.read_packet() => {
                let packet = match result {
                    Ok((packet, _)) => packet,
                    Err(err) if err.kind() == io::ErrorKind::UnexpectedEof => {
                        debug!("Stream closed");
                        break;
                    }
                    Err(err) => {
                        error!("Unexpected error: {err:?}");
                        break;
                    }
                };
                trace!("Clientbound: {packet:?}");

                if let Err(err) =
                    handle_clientbound_packet(proxy_context, conn_context, player_context, &packet)
                        .await
                {
                    error!("Error handling clientbound packet: {err}");
                    break;
                }
            },
        }
    }
}

async fn handle_clientbound_packet(
    proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    player_context: &mut PlayerContext,
    packet: &Packet<'static>,
) -> Result<()> {
    match conn_context.stage {
        ConnectionStage::Handshake => {
            return Err(Error::InvalidPacket {
                id: packet.id(),
            });
        }
        ConnectionStage::Status => {
            use stage::status::handle_clientbound_packet;
            handle_clientbound_packet(proxy_context, conn_context, player_context, packet).await?;
        }
        ConnectionStage::Login => {
            use stage::login::handle_clientbound_packet;
            handle_clientbound_packet(proxy_context, conn_context, player_context, packet).await?;
        }
        ConnectionStage::Configuration => {
            use stage::configuration::handle_clientbound_packet;
            handle_clientbound_packet(proxy_context, conn_context, player_context, packet).await?;
        }
        ConnectionStage::Play => {
            use stage::play::handle_clientbound_packet;
            handle_clientbound_packet(proxy_context, conn_context, player_context, packet).await?;
        }
    }

    Ok(())
}

async fn handle_serverbound_packet(
    proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    player_context: &mut PlayerContext,
    packet: &Packet<'static>,
) -> Result<()> {
    match conn_context.stage {
        ConnectionStage::Handshake => {
            use stage::handshake::handle_serverbound_packet;
            handle_serverbound_packet(proxy_context, conn_context, player_context, packet).await?;
        }
        ConnectionStage::Status => {
            use stage::status::handle_serverbound_packet;
            handle_serverbound_packet(proxy_context, conn_context, player_context, packet).await?;
        }
        ConnectionStage::Login => {
            use stage::login::handle_serverbound_packet;
            handle_serverbound_packet(proxy_context, conn_context, player_context, packet).await?;
        }
        ConnectionStage::Configuration => {
            use stage::configuration::handle_serverbound_packet;
            handle_serverbound_packet(proxy_context, conn_context, player_context, packet).await?;
        }
        ConnectionStage::Play => {
            use stage::play::handle_serverbound_packet;
            handle_serverbound_packet(proxy_context, conn_context, player_context, packet).await?;
        }
    }

    Ok(())
}
