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
use log::{
    debug,
    error,
    info,
    trace,
};
use tokio::net::tcp::{
    OwnedReadHalf,
    OwnedWriteHalf,
};
use tokio::net::{
    TcpListener,
    TcpStream,
};
use tokio::select;

use crate::cli::Cli;
use crate::context::{
    ConnectionContext,
    ConnectionStage,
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
use crate::stage::{
    handshake,
    status,
};

macro_rules! unwrap_or {
    ($action:expr, $result:expr $(,)?) => {
        match $result {
            Ok(value) => value,
            Err(err) => {
                ::log::error!("Unexpected error: {err:?}");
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
}

impl PacketConnectionExt for PacketConnection {
    fn new(stream: TcpStream) -> Self {
        let (read, write) = stream.into_split();
        let reader = AsyncCryptoReader::new(read);
        let writer = AsyncCryptoWriter::new(write);
        Self::new(reader, writer)
    }
}

#[tokio::main]
async fn main() {
    env_logger::init();

    let args = Cli::parse();

    let proxy_host = "0.0.0.0";
    let proxy_port = args.proxy_port;
    let proxy_addr = format!("{proxy_host}:{proxy_port}");

    let server_host = args.server_host;
    let server_port = args.server_port;
    let server_addr = format!("{server_host}:{server_port}");

    let proxy_context = ProxyContext::new(server_host, server_port);
    let proxy_context = Arc::new(proxy_context);

    let listener = TcpListener::bind(proxy_addr)
        .await
        .expect("Failed to bind to proxy address");

    while let Ok((client, client_addr)) = listener.accept().await {
        info!("Accepted client connection from {client_addr}");

        let proxy_context = Arc::clone(&proxy_context);

        let server = unwrap_or!(continue, TcpStream::connect(&server_addr).await);

        unwrap_or!(continue, client.set_nodelay(true));
        unwrap_or!(continue, server.set_nodelay(true));

        tokio::spawn(async move {
            let mut client: PacketConnection = PacketConnectionExt::new(client);
            let mut server: PacketConnection = PacketConnectionExt::new(server);

            let mut connection_stage = ConnectionStage::Handshake;

            loop {
                select! {
                    r = client.read_packet() => {
                        let packet = unwrap_packet!(r);
                        trace!("Serverbound: {packet:?}");
                        unwrap_or!(
                            break,
                            handle_serverbound_packet(
                                &proxy_context,
                                ConnectionContext::new(
                                    &mut client,
                                    &mut server,
                                    &mut connection_stage,
                                ),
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
                                ConnectionContext::new(
                                    &mut client,
                                    &mut server,
                                    &mut connection_stage,
                                ),
                                &packet,
                            ).await,
                        );
                    },
                }
            }

            info!("Closed connection for client {client_addr}");
        });
    }
}

async fn handle_clientbound_packet(
    proxy_context: &ProxyContext,
    conn_context: ConnectionContext<'_>,
    packet: &Packet<'static>,
) -> Result<()> {
    match conn_context.stage {
        ConnectionStage::Handshake => {
            return Err(Error::InvalidPacket {
                id: packet.id(),
            });
        }
        ConnectionStage::Status => {
            status::handle_clientbound_packet(proxy_context, conn_context, packet).await?;
        }
        ConnectionStage::Login => {
            conn_context.client.write_packet(packet).await?;
        }
        ConnectionStage::Configuration => {
            conn_context.client.write_packet(packet).await?;
        }
        ConnectionStage::Play => {
            conn_context.client.write_packet(packet).await?;
        }
    }

    Ok(())
}

async fn handle_serverbound_packet(
    proxy_context: &ProxyContext,
    conn_context: ConnectionContext<'_>,
    packet: &Packet<'static>,
) -> Result<()> {
    match conn_context.stage {
        ConnectionStage::Handshake => {
            handshake::handle_serverbound_packet(proxy_context, conn_context, packet).await?;
        }
        ConnectionStage::Status => {
            status::handle_serverbound_packet(proxy_context, conn_context, packet).await?;
        }
        ConnectionStage::Login => {
            conn_context.server.write_packet(packet).await?;
        }
        ConnectionStage::Configuration => {
            conn_context.server.write_packet(packet).await?;
        }
        ConnectionStage::Play => {
            conn_context.server.write_packet(packet).await?;
        }
    }

    Ok(())
}
