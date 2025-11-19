mod cli;
mod context;
mod error;
mod frame;
#[macro_use]
mod packet;
mod stage;
mod util;

use std::sync::Arc;

use clap::Parser as _;
use crypto_stream::{
    AsyncCryptoReader,
    AsyncCryptoWriter,
};
use key_exchange::KeyExchange;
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
use crate::packet::{
    Packet,
    PacketChannel,
};
use crate::util::generate_verify_token;

macro_rules! unwrap_or {
    ($action:expr, $result:expr $(,)?) => {
        match $result {
            Ok(value) => value,
            Err(err) => {
                ::tracing::error!("Unexpected error: {err:?}");
                $action;
            }
        }
    };
}

macro_rules! unwrap_packet {
    ($result:expr) => {
        match $result {
            Ok((packet, _)) => packet,
            Err(Error::Io(err)) if err.kind() == ::std::io::ErrorKind::UnexpectedEof => {
                debug!("Stream closed");
                break;
            }
            Err(err) => {
                error!("Unexpected error: {err:?}");
                break;
            }
        }
    };
}

type PacketConnection =
    PacketChannel<AsyncCryptoReader<OwnedReadHalf>, AsyncCryptoWriter<OwnedWriteHalf>>;

trait PacketConnectionExt {
    fn new(stream: TcpStream) -> Self;
    fn enable_encryption(
        &mut self,
        shared_secret: &[u8; 16],
    );
}

impl PacketConnectionExt for PacketConnection {
    fn new(stream: TcpStream) -> Self {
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
        rsa,
        verify_token,
    };
    let proxy_context = Arc::new(proxy_context);

    let listener = TcpListener::bind(proxy_addr)
        .await
        .expect("Failed to bind to proxy address");

    while let Ok((client, client_addr)) = listener.accept().await {
        let connection_span = tracing::info_span!(
            "connection",
            client.addr = %client_addr
        );

        let enter = connection_span.enter();

        info!("Accepted client connection");

        let proxy_context = Arc::clone(&proxy_context);

        let server = unwrap_or!(continue, TcpStream::connect(&server_addr).await);

        unwrap_or!(continue, client.set_nodelay(true));
        unwrap_or!(continue, server.set_nodelay(true));

        drop(enter);

        tokio::spawn(
            async move {
                let mut client: PacketConnection = PacketConnectionExt::new(client);
                let mut server: PacketConnection = PacketConnectionExt::new(server);

                let mut connection_stage = ConnectionStage::Handshake;

                let mut player_context = PlayerContext {
                    name: None,
                    online_uuid: None,
                    offline_uuid: None,
                    properties: None,
                };

                loop {
                    select! {
                        r = client.read_packet() => {
                            let packet = unwrap_packet!(r);
                            trace!("Serverbound: {packet:?}");
                            unwrap_or!(
                                break,
                                handle_serverbound_packet(
                                    &proxy_context,
                                    ConnectionContext {
                                        client: &mut client,
                                        server: &mut server,
                                        stage: &mut connection_stage,
                                    },
                                    &mut player_context,
                                    &packet,
                                ).await,
                            );
                        },
                        r = server.read_packet() => {
                            let packet = unwrap_packet!(r);
                            trace!("Clientbound: {packet:?}");
                            unwrap_or!(
                                break,
                                handle_clientbound_packet(
                                    &proxy_context,
                                    ConnectionContext {
                                        client: &mut client,
                                        server: &mut server,
                                        stage: &mut connection_stage,
                                    },
                                    &mut player_context,
                                    &packet,
                                ).await,
                            );
                        },
                    }
                }

                info!("Closed connection for client");
            }
            .instrument(connection_span),
        );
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

async fn handle_clientbound_packet(
    proxy_context: &ProxyContext,
    conn_context: ConnectionContext<'_>,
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
    conn_context: ConnectionContext<'_>,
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
