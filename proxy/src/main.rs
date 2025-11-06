extern crate alloc;

mod stage;
mod state;
mod util;

use alloc::sync::Arc;
use core::time::Duration;
use std::net::{
    TcpListener,
    TcpStream,
};
use std::thread;

use anyhow::{
    Error,
    Result,
    anyhow,
};
use clap::Parser;
use framed_transport::FramedStream;
use framed_transport::error::TransportError;
use log::{
    error,
    info,
    trace,
};

use crate::stage::{
    configuration,
    handshake,
    login,
    play,
    status,
};
use crate::state::{
    ConnectionStage,
    SharedConnectionState,
};

#[derive(Parser, Debug)]
#[command(about, version, author)]
struct Cli {
    #[arg(long, env, default_value = "35565")]
    proxy_port: u16,
    #[arg(long, env)]
    server_host: String,
    #[arg(long, env, default_value = "25565")]
    server_port: u16,
}

fn main() {
    env_logger::init();

    let args = Cli::parse();

    let proxy_host = "0.0.0.0";
    let proxy_port = args.proxy_port;
    let proxy_addr = format!("{proxy_host}:{proxy_port}");

    let server_host = args.server_host;
    let server_port = args.server_port;
    let server_addr = format!("{server_host}:{server_port}");

    let listener = TcpListener::bind(proxy_addr).expect("Failed to bind to proxy address");

    // Single RSA key pair used for client login encryption across connections.
    let rsa = key_exchange::KeyExchange::generate().expect("Failed to generate RSA keypair");
    let rsa = Arc::new(rsa);

    for client in listener.incoming() {
        let client = match client {
            Ok(client) => client,
            Err(err) => {
                error!("Failed to accept client connection: {err}");
                continue;
            }
        };

        if let Ok(client_addr) = client.peer_addr() {
            info!("Accepted client connection from {client_addr}",);
        }

        let server = match TcpStream::connect(&server_addr) {
            Ok(server) => server,
            Err(err) => {
                error!("Failed to connect to server: {err}");
                continue;
            }
        };

        if let Err(err) = client.set_nodelay(true) {
            error!("Failed to set client nodelay: {err}");
            continue;
        }
        if let Err(err) = server.set_nodelay(true) {
            error!("Failed to set server nodelay: {err}");
            continue;
        }

        if let Err(err) = client.set_read_timeout(Some(Duration::from_millis(200))) {
            error!("Failed to set client read timeout: {err}");
            continue;
        }
        if let Err(err) = server.set_read_timeout(Some(Duration::from_millis(200))) {
            error!("Failed to set server read timeout: {err}");
            continue;
        }

        let client_stream = match FramedStream::new(client) {
            Ok(client_read) => client_read,
            Err(err) => {
                error!("Failed to create client stream: {err}");
                continue;
            }
        };
        let server_stream = match FramedStream::new(server) {
            Ok(server_read) => server_read,
            Err(err) => {
                error!("Failed to create server stream: {err}");
                continue;
            }
        };

        let mut clientbound_client_stream = client_stream.clone();
        let mut clientbound_server_stream = server_stream.clone();

        let mut serverbound_client_stream = client_stream;
        let mut serverbound_server_stream = server_stream;

        let connection_state =
            SharedConnectionState::new(server_host.clone(), server_port, Arc::clone(&rsa));

        let clientbound_state = connection_state.clone();
        let serverbound_state = connection_state;

        thread::spawn(move || {
            if let Err(err) = relay_clientbound_packets(
                &mut clientbound_client_stream,
                &mut clientbound_server_stream,
                &clientbound_state,
            ) {
                error!("Failed to relay clientbound packets: {err}");
                clientbound_state.set_stage(ConnectionStage::End);
            }
        });

        thread::spawn(move || {
            if let Err(err) = relay_serverbound_packets(
                &mut serverbound_client_stream,
                &mut serverbound_server_stream,
                &serverbound_state,
            ) {
                error!("Failed to relay serverbound packets: {err}");
                serverbound_state.set_stage(ConnectionStage::End);
            }
        });
    }
}

fn relay_clientbound_packets(
    client_stream: &mut FramedStream,
    server_stream: &mut FramedStream,
    state: &SharedConnectionState,
) -> Result<(), Error> {
    while !matches!(state.stage(), ConnectionStage::End) {
        let packet = match server_stream.read_packet() {
            Ok(packet) => packet,
            Err(TransportError::Timeout) => {
                trace!("Timeout while reading clientbound packet");
                continue;
            }
            Err(_) if matches!(state.stage(), ConnectionStage::End) => return Ok(()),
            Err(err) => return Err(anyhow!("Failed to read clientbound packet: {err}")),
        };

        match state.stage() {
            ConnectionStage::Handshake => {
                return Err(anyhow!("Invalid stage: {:?}", ConnectionStage::Handshake));
            }
            ConnectionStage::Status => {
                status::relay_clientbound_packet(client_stream, server_stream, state, &packet)?;
            }
            ConnectionStage::Login => {
                login::relay_clientbound_packet(client_stream, server_stream, state, &packet)?;
            }
            ConnectionStage::Configuration => configuration::relay_clientbound_packet(
                client_stream,
                server_stream,
                state,
                &packet,
            )?,
            ConnectionStage::Play => {
                play::relay_clientbound_packet(client_stream, server_stream, state, &packet)?;
            }
            ConnectionStage::End => return Ok(()),
        }
    }

    Ok(())
}

fn relay_serverbound_packets(
    client_stream: &mut FramedStream,
    server_stream: &mut FramedStream,
    state: &SharedConnectionState,
) -> Result<(), Error> {
    while !matches!(state.stage(), ConnectionStage::End) {
        let packet = match client_stream.read_packet() {
            Ok(packet) => packet,
            Err(TransportError::Timeout) => {
                trace!("Timeout while reading serverbound packet");
                continue;
            }
            Err(_) if matches!(state.stage(), ConnectionStage::End) => return Ok(()),
            Err(err) => return Err(anyhow!("Failed to read serverbound packet: {err}")),
        };

        match state.stage() {
            ConnectionStage::Handshake => {
                handshake::relay_serverbound_packet(client_stream, server_stream, state, &packet)?;
            }
            ConnectionStage::Status => {
                status::relay_serverbound_packet(client_stream, server_stream, state, &packet)?;
            }
            ConnectionStage::Login => {
                login::relay_serverbound_packet(client_stream, server_stream, state, &packet)?;
            }
            ConnectionStage::Configuration => configuration::relay_serverbound_packet(
                client_stream,
                server_stream,
                state,
                &packet,
            )?,
            ConnectionStage::Play => {
                play::relay_serverbound_packet(client_stream, server_stream, state, &packet)?;
            }
            ConnectionStage::End => return Ok(()),
        }
    }

    Ok(())
}
