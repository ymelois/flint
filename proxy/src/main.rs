mod cli;
mod context;
mod error;
#[macro_use]
mod packet;
mod handler;
mod util;

use std::collections::HashMap;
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
use tokio::task::JoinHandle;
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
use crate::error::Result;
use crate::handler::Status;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Clientbound,
    Serverbound,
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

    let mut connections = HashMap::<_, JoinHandle<_>>::new();

    while let Ok((client, client_addr)) = listener.accept().await {
        let proxy_context = Arc::clone(&proxy_context);

        // Remove any existing connection for the client
        if let Some(connection) = connections.remove(&client_addr) {
            debug!("Removing existing connection for client {}", client_addr);
            if !connection.is_finished() {
                error!(
                    "Connection for client {} is not finished, aborting",
                    client_addr
                );
                connection.abort();
            }
        }

        let connection = tokio::spawn(async move {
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

        // We can safely ignore the result of the insert operation
        // as it is handled before spawning the connection task
        _ = connections.insert(client_addr, connection);
    }

    // Cleanup connections when the proxy is shutting down
    for (_, connection) in connections.drain() {
        if !connection.is_finished() {
            connection.abort();
        }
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

                match handle_packet(
                    proxy_context,
                    conn_context,
                    player_context,
                    Direction::Serverbound,
                    &packet,
                )
                .await
                {
                    Ok(Status::Pass) => {}
                    Ok(Status::Continue) => {}
                    Ok(Status::Break) => break,
                    Err(err) => {
                        error!("Error handling serverbound packet: {err}");
                        break;
                    }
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

                match handle_packet(
                    proxy_context,
                    conn_context,
                    player_context,
                    Direction::Clientbound,
                    &packet,
                )
                .await
                {
                    Ok(Status::Pass) => {}
                    Ok(Status::Continue) => {}
                    Ok(Status::Break) => break,
                    Err(err) => {
                        error!("Error handling serverbound packet: {err}");
                        break;
                    }
                }
            },
        }
    }
}

macro_rules! handlers {
    (
        $proxy_context:expr,
        $conn_context:expr,
        $player_context:expr,
        $direction:expr,
        $packet:expr,[$($handler:expr),+ $(,)?]
    ) => {
        $(
            match $handler($proxy_context,
                $conn_context,
                $player_context,
                $direction,
                $packet,
            )
            .await?
            {
                Status::Pass => {}
                status => return Ok(status),
            }
        )+
    };
}

async fn handle_packet(
    proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status> {
    handlers!(
        proxy_context,
        conn_context,
        player_context,
        direction,
        packet,
        [
            handler::handle_stage,
            handler::handle_compression,
            handler::handle_encryption,
            handler::custom_status,
            handler::passthrough,
        ]
    );

    Ok(Status::Pass)
}
