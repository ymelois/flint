mod cli;
mod context;
mod error;
mod handler;
mod state;
mod util;

use std::collections::HashMap;
use std::io;
use std::sync::Arc;

use clap::Parser as _;
use key_exchange::KeyExchange;
use packet_io::Packet;
use tokio::net::{
    TcpListener,
    TcpStream,
};
use tokio::sync::mpsc;
use tokio::{
    select,
    signal,
};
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
    Player,
    PlayerContext,
    PlayerUuid,
    ProxyContext,
};
use crate::error::Result;
use crate::handler::Status;
use crate::state::{
    Command,
    ProxyState,
};
use crate::util::generate_verify_token;
use crate::util::packet_ext::{
    PacketDuplex,
    PacketDuplexExt as _,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Clientbound,
    Serverbound,
}

#[tokio::main]
async fn main() {
    init_tracing();

    select! {
        () = run() => {}
        _ = signal::ctrl_c() => {
            info!("Received SIGINT, shutting down");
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

async fn run() {
    let args = Cli::parse();

    let proxy_host = "0.0.0.0";
    let proxy_port = args.proxy_port;

    let server_host = args.server_host;
    let server_port = args.server_port;

    let rsa = KeyExchange::generate().expect("Failed to generate RSA keypair");
    let verify_token = generate_verify_token();

    let proxy_context = ProxyContext {
        proxy_host,
        proxy_port,
        server_host,
        server_port,
        rsa,
        verify_token,
    };

    let (commands_tx, commands_rx) = mpsc::unbounded_channel::<Command>();

    let proxy_state = ProxyState {
        commands_tx,
    };

    select! {
        () = run_commands(commands_rx) => {}
        () = run_listener(proxy_state, proxy_context) => {}
    }
}

async fn run_commands(mut commands_rx: mpsc::UnboundedReceiver<Command>) {
    let mut players = HashMap::<PlayerUuid, Arc<Player>>::new();

    while let Some(command) = commands_rx.recv().await {
        match command {
            Command::AddPlayer(player) => {
                trace!("Adding player: {player:?}");
                players.insert(player.uuid, player);
            }
            Command::RemovePlayer(player_uuid) => {
                if let Some(player) = players.remove(&player_uuid) {
                    trace!("Removed player: {player:?}");
                }
            }
            Command::GetPlayers(tx) => {
                if tx.send(players.clone()).is_err() {
                    error!("Failed to send players");
                }
            }
        }
    }
}

async fn run_listener(
    proxy_state: ProxyState,
    proxy_context: ProxyContext,
) {
    let proxy_state = Arc::new(proxy_state);
    let proxy_context = Arc::new(proxy_context);

    let proxy_addr = (proxy_context.proxy_host, proxy_context.proxy_port);

    let listener = TcpListener::bind(proxy_addr)
        .await
        .expect("Failed to bind to proxy address");

    while let Ok((client, client_addr)) = listener.accept().await {
        let proxy_state = Arc::clone(&proxy_state);
        let proxy_context = Arc::clone(&proxy_context);

        tokio::spawn(async move {
            let connection_span = info_span!(
                "connection",
                client.addr = %client_addr,
            );

            async move {
                info!("Accepted client connection");

                let server_addr = (
                    proxy_context.server_host.as_str(),
                    proxy_context.server_port,
                );

                let server = match TcpStream::connect(server_addr).await {
                    Ok(server) => server,
                    Err(err) => {
                        error!("Failed to connect to server: {}", err);
                        return;
                    }
                };

                let client = match PacketDuplex::try_from_stream(client) {
                    Ok(client) => client,
                    Err(err) => {
                        error!("Failed to create PacketDuplex for client: {}", err);
                        return;
                    }
                };

                let server = match PacketDuplex::try_from_stream(server) {
                    Ok(server) => server,
                    Err(err) => {
                        error!("Failed to create PacketDuplex for server: {}", err);
                        return;
                    }
                };

                let mut connection_context = ConnectionContext {
                    client,
                    server,
                    stage: ConnectionStage::Handshake,
                };

                let mut player_context = PlayerContext {
                    player: None,
                };

                handle_connection(
                    &proxy_state,
                    &proxy_context,
                    &mut connection_context,
                    &mut player_context,
                )
                .await;

                if let Some(player) = player_context.player
                    && let Err(err) = proxy_state.remove_player(player.uuid)
                {
                    error!("Failed to remove player: {err}");
                }

                info!("Closed connection for client");
            }
            .instrument(connection_span)
            .await;
        });
    }
}

async fn handle_connection(
    proxy_state: &ProxyState,
    proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    player_context: &mut PlayerContext,
) {
    loop {
        let Ok((direction, packet)) = read_packet(conn_context).await else {
            break;
        };

        match handle_packet(
            proxy_state,
            proxy_context,
            conn_context,
            player_context,
            direction,
            &packet,
        )
        .await
        {
            Ok(Status::Pass) => {}
            Ok(Status::Continue) => {}
            Ok(Status::Break) => break,
            Err(err) => {
                error!("Error handling {direction:?} packet: {err}");
                break;
            }
        }
    }
}

async fn read_packet(
    conn_context: &mut ConnectionContext
) -> Result<(Direction, Packet<'static>), io::Error> {
    select! {
        result = conn_context.client.read_packet() => {
            match result {
                Ok((packet, _)) => {
                    trace!("Clientbound: {packet:?}");
                    Ok((Direction::Serverbound, packet))
                }
                Err(err) if err.kind() == io::ErrorKind::UnexpectedEof => {
                    debug!("Server stream closed");
                    Err(err)
                }
                Err(err) => {
                    error!("Unexpected error: {err:?}");
                    Err(err)
                }
            }
        },
        result = conn_context.server.read_packet() => {
            match result {
                Ok((packet, _)) => {
                    trace!("Serverbound: {packet:?}");
                    Ok((Direction::Clientbound, packet))
                }
                Err(err) if err.kind() == io::ErrorKind::UnexpectedEof => {
                    debug!("Client stream closed");
                    Err(err)
                }
                Err(err) => {
                    error!("Unexpected error: {err:?}");
                    Err(err)
                }
            }
        },
    }
}

macro_rules! handlers {
    (
        $proxy_state:expr,
        $proxy_context:expr,
        $conn_context:expr,
        $player_context:expr,
        $direction:expr,
        $packet:expr,[$($handler:expr),+ $(,)?]
    ) => {
        $(
            match $handler(
                $proxy_state,
                $proxy_context,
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
    proxy_state: &ProxyState,
    proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status> {
    handlers!(
        proxy_state,
        proxy_context,
        conn_context,
        player_context,
        direction,
        packet,
        [
            handler::legacy_handler,
            handler::stage_handler,
            handler::compression_handler,
            handler::encryption_handler,
            handler::status_handler,
            handler::passthrough,
        ]
    );

    Ok(Status::Pass)
}
