//! Flint is a proxy for your minecraft server.

mod cli;
mod client;
mod config;
mod error;
mod server;

use std::process::ExitCode;
use std::sync::Arc;

use clap::Parser as _;
use flint_protocol::FrameCodec;
use futures::SinkExt as _;
use tokio::net::TcpListener;
use tokio::{
    select,
    signal,
};
use tokio_stream::StreamExt as _;
use tokio_util::codec::{
    FramedRead,
    FramedWrite,
};
use tracing::{
    Instrument as _,
    debug,
    error,
    info_span,
    trace,
};
use tracing_subscriber::EnvFilter;

use crate::cli::Args;
use crate::client::{
    ClientListener as _,
    ClientSession,
};
use crate::config::Config;
use crate::error::Error;
use crate::server::{
    ServerConnection,
    ServerRegistry,
};

/// The name of the crate.
const CARGO_CRATE_NAME: &str = env!("CARGO_CRATE_NAME");

#[tokio::main]
async fn main() -> ExitCode {
    init_tracing();

    select! {
        Err(err) = run() => {
            error!(error = %err);
            return ExitCode::FAILURE;
        },
        _ = signal::ctrl_c() => debug!("Received SIGINT, shutting down"),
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

    let registry = ServerRegistry::new(config);
    let registry = Arc::new(registry);

    loop {
        let registry = Arc::clone(&registry);

        let client = match listener.accept_client().await {
            Ok(res) => res,
            Err(err) => {
                error!("could not get client: {err}");
                continue;
            }
        };

        let connection_span = info_span!("connect", %client.addr);

        tokio::spawn(
            async move {
                if let Err(err) = run_client_connection(&registry, client).await {
                    error!(error = %err);
                }
            }
            .instrument(connection_span),
        );
    }
}

/// Connects the client to the server.
async fn run_client_connection(
    registry: &ServerRegistry,
    client: ClientSession,
) -> Result<(), Error> {
    trace!("Accepted client connection");

    let server = registry.connect_default().await?;

    proxy_loop(client, server).await?;

    trace!("Closed connection for client");
    Ok(())
}

/// Runs the proxy packet handling.
async fn proxy_loop(
    client: ClientSession,
    server: ServerConnection,
) -> Result<(), Error> {
    let (client_read, client_write) = client.stream.into_split();
    let (server_read, server_write) = server.stream.into_split();

    let mut framed_client_read = FramedRead::new(client_read, FrameCodec);
    let mut framed_client_write = FramedWrite::new(client_write, FrameCodec);

    let mut framed_server_read = FramedRead::new(server_read, FrameCodec);
    let mut framed_server_write = FramedWrite::new(server_write, FrameCodec);

    loop {
        select! {
            Some(res) = framed_client_read.next() => {
                let frame = res?;
                trace!(?frame);
                framed_server_write.send(frame).await?;
            },
            Some(res) = framed_server_read.next() => {
                let frame = res?;
                trace!(?frame);
                framed_client_write.send(frame).await?;
            },
            else => return Ok(()),
        }
    }
}
