extern crate alloc;

mod connection;
mod error;
mod stage;

use std::net::{
    TcpListener,
    TcpStream,
};
use std::thread;

use clap::Parser;
use log::{
    error,
    info,
    trace,
};

use crate::connection::{
    Connection,
    ConnectionStage,
};
use crate::error::Error;
use crate::stage::{
    configuration,
    handshake,
    login,
    play,
    status,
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

        let connection = match Connection::new(&client, &server, &server_host, server_port) {
            Ok(connection) => connection,
            Err(err) => {
                error!("Failed to create connection: {err}");
                continue;
            }
        };

        thread::spawn(move || {
            if let Err(err) = handle_connection(connection) {
                error!("Failed to handle connection: {err}");
            }
        });
    }
}

fn handle_connection(connection: Connection) -> Result<(), Error> {
    let mut clientbound_connection = connection.try_clone()?;
    let mut serverbound_connection = connection;

    let clientbound_relay = thread::spawn(move || {
        relay_clientbound_packets(&mut clientbound_connection)
            .inspect_err(|_| clientbound_connection.set_stage(ConnectionStage::End))
    });
    let serverbound_relay = thread::spawn(move || {
        relay_serverbound_packets(&mut serverbound_connection)
            .inspect_err(|_| serverbound_connection.set_stage(ConnectionStage::End))
    });

    clientbound_relay.join().map_err(|_| Error::ThreadJoin)??;
    serverbound_relay.join().map_err(|_| Error::ThreadJoin)??;

    Ok(())
}

fn relay_clientbound_packets(connection: &mut Connection) -> Result<(), Error> {
    while connection.stage() != ConnectionStage::End {
        let packet = match connection.read_server() {
            Ok(packet) => packet,
            Err(err) if err.is_timeout() => {
                trace!("Timeout while reading clientbound packet");
                continue;
            }
            // Handle false negative errors when the connection is ended
            Err(_) if connection.stage() == ConnectionStage::End => return Ok(()),
            Err(err) => return Err(err.context("Clientbound")),
        };

        match connection.stage() {
            ConnectionStage::Handshake => {
                // Handshake stage does not send packets to the client
                return Err(Error::InvalidStage(ConnectionStage::Handshake));
            }
            ConnectionStage::Status => {
                status::relay_clientbound_packet(connection, &packet)?;
            }
            ConnectionStage::Login => {
                login::relay_clientbound_packet(connection, &packet)?;
            }
            ConnectionStage::Configuration => {
                configuration::relay_clientbound_packet(connection, &packet)?;
            }
            ConnectionStage::Play => {
                play::relay_clientbound_packet(connection, &packet)?;
            }
            ConnectionStage::End => return Ok(()),
        }
    }

    Ok(())
}

fn relay_serverbound_packets(connection: &mut Connection) -> Result<(), Error> {
    while connection.stage() != ConnectionStage::End {
        let packet = match connection.read_client() {
            Ok(packet) => packet,
            Err(err) if err.is_timeout() => {
                trace!("Timeout while reading serverbound packet");
                continue;
            }
            // Handle false negative errors when the connection is ended
            Err(_) if connection.stage() == ConnectionStage::End => return Ok(()),
            Err(err) => return Err(err.context("Serverbound")),
        };

        match connection.stage() {
            ConnectionStage::Handshake => {
                handshake::relay_serverbound_packet(connection, &packet)?;
            }
            ConnectionStage::Status => {
                status::relay_serverbound_packet(connection, &packet)?;
            }
            ConnectionStage::Login => {
                login::relay_serverbound_packet(connection, &packet)?;
            }
            ConnectionStage::Configuration => {
                configuration::relay_serverbound_packet(connection, &packet)?;
            }
            ConnectionStage::Play => {
                play::relay_serverbound_packet(connection, &packet)?;
            }
            ConnectionStage::End => return Ok(()),
        }
    }

    Ok(())
}
