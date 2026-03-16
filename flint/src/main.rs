//! Flint is a proxy for your Minecraft server.

mod cli;
mod client;
mod config;
mod connection;
mod error;
mod handler;
mod server;

use std::process::ExitCode;
use std::sync::Arc;

use clap::Parser as _;
use flint_protocol::handshake::{
    Handshake,
    Intent,
};
use flint_protocol::types::TextComponent;
use tokio::net::TcpListener;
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
};
use tracing_subscriber::EnvFilter;

use crate::cli::Args;
use crate::client::ClientListener as _;
use crate::config::Config;
use crate::connection::Connection;
use crate::error::Error;
use crate::handler::{
    disconnect_login,
    handle_client_login,
    handle_server_login,
    handle_status,
    proxy_loop,
};
use crate::server::ServerRegistry;

/// The name of the crate.
const CARGO_CRATE_NAME: &str = env!("CARGO_CRATE_NAME");

#[tokio::main]
async fn main() -> ExitCode {
    init_tracing();

    select! {
        Err(err) = run() => {
            error!(%err, "Fatal error");
            return ExitCode::FAILURE;
        },
        _ = signal::ctrl_c() => info!("Received SIGINT, shutting down"),
    }

    ExitCode::SUCCESS
}

/// Initializes tracing with logging to stdout.
///
/// The default log level is `INFO`.
fn init_tracing() {
    let env_filter = EnvFilter::builder()
        .with_default_directive(
            format!("{CARGO_CRATE_NAME}=info")
                .parse()
                .expect("malformed directive"),
        )
        .from_env_lossy();

    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_target(true)
        .with_ansi(true)
        .init();
}

/// Runs the proxy listener loop.
#[tracing::instrument]
async fn run() -> Result<(), Error> {
    let args = Args::parse();

    let config = Config::read(args.config_path).await?;

    let listener = TcpListener::bind(config.proxy.bind).await?;
    info!(bind = %config.proxy.bind, "Listening");

    let registry = ServerRegistry::new(config);
    let registry = Arc::new(registry);

    loop {
        let registry = Arc::clone(&registry);

        let client = match listener.accept_client().await {
            Ok(res) => res,
            Err(err) => {
                error!(%err, "Failed to accept client");
                continue;
            }
        };

        let connection_span = info_span!("connection", addr = %client.addr);

        tokio::spawn(
            async move {
                debug!("Accepted connection");

                if let Err(err) = run_client_connection(&registry, client).await {
                    error!(%err);
                }

                debug!("Connection closed");
            }
            .instrument(connection_span),
        );
    }
}

/// Handles a single client connection through all protocol phases.
async fn run_client_connection(
    registry: &ServerRegistry,
    mut client: Connection,
) -> Result<(), Error> {
    // Phase 1: Read handshake
    let handshake = client.read::<Handshake>().await?;
    debug!(
        intent = ?handshake.intention,
        protocol = ?handshake.protocol_version,
        "Received handshake",
    );

    let transferred = match handshake.intention {
        Intent::Status => {
            handle_status(client).await?;
            return Ok(());
        }
        Intent::Login => false,
        Intent::Transfer => {
            if !registry.config().proxy.accepts_transfers {
                debug!("Rejected transfer (accepts_transfers is disabled)");
                let reason =
                    TextComponent::translatable("multiplayer.disconnect.transfers_disabled");
                disconnect_login(client, reason).await?;
                return Ok(());
            }
            true
        }
    };

    // Phase 2: Handle login with client
    let mut client = handle_client_login(client, registry, transferred).await?;

    // Phase 3: Connect to backend
    let mut server = registry.connect_default().await?;
    debug!(server = %server.addr, "Connected to backend");
    handle_server_login(&mut server, &mut client, handshake).await?;

    // Phase 4: Forward configuration + play
    proxy_loop(client, server).await?;

    Ok(())
}
