//! Flint is a proxy for your minecraft server.

mod cli;
mod error;

use clap::Parser as _;
use tokio::net::{
    TcpListener,
    TcpStream,
    ToSocketAddrs,
};
use tokio::{
    io,
    select,
    signal,
};
use tracing::{
    Instrument as _,
    error,
    info,
    info_span,
};
use tracing_subscriber::EnvFilter;

use crate::cli::Args;
use crate::error::Error;

/// The name of the crate.
const CARGO_CRATE_NAME: &str = env!("CARGO_CRATE_NAME");

#[tokio::main]
async fn main() -> Result<(), Error> {
    init_tracing();

    select! {
        res = run() => res?,
        _ = signal::ctrl_c() => info!("Received SIGINT, shutting down"),
    }

    Ok(())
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

    let proxy_addr = (args.proxy_ip, args.proxy_port);
    let server_addr = (args.server_ip, args.server_port);

    let listener = TcpListener::bind(proxy_addr).await?;

    loop {
        let (client, client_addr) = match listener.accept().await {
            Ok(res) => res,
            Err(err) => {
                error!("could not get client: {err}");
                continue;
            }
        };

        let connection_span = info_span!("connect", %client_addr);

        tokio::spawn(
            async move {
                if let Err(err) = connect(client, server_addr).await {
                    error!(error = %err);
                }
            }
            .instrument(connection_span),
        );
    }
}

/// Connects the client to the server.
async fn connect<A>(
    mut client: TcpStream,
    server_addr: A,
) -> Result<(), Error>
where
    A: ToSocketAddrs,
{
    info!("Accepted client connection");

    let mut server = TcpStream::connect(server_addr).await?;

    client.set_nodelay(true)?;
    server.set_nodelay(true)?;

    io::copy_bidirectional(&mut client, &mut server).await?;

    info!("Closed connection for client");
    Ok(())
}
