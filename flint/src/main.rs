//! Flint is a proxy for your minecraft server.

mod cli;
mod config;
mod error;

use std::process::ExitCode;
use std::sync::Arc;

use clap::Parser as _;
use tokio::net::{
    TcpListener,
    TcpStream,
};
use tokio::{
    io,
    select,
    signal,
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
use crate::config::Config;
use crate::error::Error;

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
    let config = Arc::new(config);

    let listener = TcpListener::bind(config.proxy.bind).await?;

    loop {
        let (client, client_addr) = match listener.accept().await {
            Ok(res) => res,
            Err(err) => {
                error!("could not get client: {err}");
                continue;
            }
        };

        client.set_nodelay(true)?;

        let config = Arc::clone(&config);

        let connection_span = info_span!("connect", %client_addr);

        tokio::spawn(
            async move {
                if let Err(err) = run_client_connection(config, client).await {
                    error!(error = %err);
                }
            }
            .instrument(connection_span),
        );
    }
}

/// Connects the client to the server.
async fn run_client_connection(
    config: Arc<Config>,
    mut client: TcpStream,
) -> Result<(), Error> {
    trace!("Accepted client connection");

    let default_server = config.default_server();

    let mut server = TcpStream::connect(default_server.address).await?;

    server.set_nodelay(true)?;

    io::copy_bidirectional(&mut client, &mut server).await?;

    trace!("Closed connection for client");
    Ok(())
}
