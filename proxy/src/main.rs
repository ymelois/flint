mod cli;
mod context;
mod error;
mod frame;
#[macro_use]
mod packet;
mod stage;
mod util;

use std::net::{
    Shutdown,
    TcpListener,
    TcpStream,
};
use std::sync::Arc;
use std::{
    io,
    thread,
};

use clap::Parser as _;
use crossbeam_channel::{
    Sender,
    select,
    unbounded,
};
use crypto_stream::CryptoReader;
use log::{
    info,
    trace,
};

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
    PacketReader,
    PacketWriter,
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
                ::log::error!("Unexpected error: {err}");
                $action;
            }
        }
    };
}

macro_rules! recv_packet {
    ($result:expr) => {
        match $result {
            Ok(packet) => packet,
            Err(err) => match ::crossbeam_channel::TryRecvError::from(err) {
                ::crossbeam_channel::TryRecvError::Empty => {
                    ::log::warn!("Receiving packet on an empty channel, retrying...");
                    continue;
                }
                ::crossbeam_channel::TryRecvError::Disconnected => {
                    ::log::debug!("Channel disconnected");
                    break;
                }
            },
        }
    };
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

    let proxy_context = ProxyContext::new(server_host, server_port);
    let proxy_context = Arc::new(proxy_context);

    let listener = TcpListener::bind(proxy_addr).expect("Failed to bind to proxy address");

    for client in listener.incoming() {
        let proxy_context = Arc::clone(&proxy_context);

        let client = unwrap_or!(continue, client);

        let client_addr = unwrap_or!(continue, client.peer_addr());
        info!("Accepted client connection from {client_addr}");

        let server = unwrap_or!(continue, TcpStream::connect(&server_addr));

        unwrap_or!(continue, client.set_nodelay(true));
        unwrap_or!(continue, server.set_nodelay(true));

        let (tx_client, rx_client) = unbounded::<Packet>();
        let (tx_server, rx_server) = unbounded::<Packet>();

        let client_read = unwrap_or!(continue, client.try_clone());
        let server_read = unwrap_or!(continue, server.try_clone());

        let client_write = unwrap_or!(continue, client.try_clone());
        let server_write = unwrap_or!(continue, server.try_clone());

        let client_reader = spawn_reader(client_read, tx_client);
        let server_reader = spawn_reader(server_read, tx_server);

        thread::spawn(move || {
            let mut client_write = PacketWriter::new(client_write);
            let mut server_write = PacketWriter::new(server_write);

            let mut connection_stage = ConnectionStage::Handshake;

            let mut connection_context = ConnectionContext::new(
                &rx_client,
                &rx_server,
                &mut client_write,
                &mut server_write,
                &mut connection_stage,
            );

            loop {
                select! {
                    recv(rx_client) -> r => {
                        let packet = recv_packet!(r);
                        trace!("Serverbound: {packet:?}");
                        unwrap_or!(
                            break,
                            handle_serverbound_packet(
                                &proxy_context,
                                &mut connection_context,
                                packet,
                            ),
                        );
                    },
                    recv(rx_server) -> r => {
                        let packet = recv_packet!(r);
                        trace!("Clientbound: {packet:?}");
                        unwrap_or!(
                            break,
                            handle_clientbound_packet(
                                &proxy_context,
                                &mut connection_context,
                                packet,
                            ),
                        );
                    },
                };
            }

            _ = client.shutdown(Shutdown::Both);
            _ = server.shutdown(Shutdown::Both);

            _ = client_reader.join();
            _ = server_reader.join();

            info!("Closed connection for client {client_addr}");
        });
    }
}

fn spawn_reader(
    stream: TcpStream,
    tx: Sender<Packet<'static>>,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut reader = PacketReader::new(CryptoReader::new(stream));

        while let Ok((packet, _)) = reader.read_packet() {
            _ = tx.send(packet);
        }
    })
}

fn handle_clientbound_packet<CW, SW>(
    proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext<'_, CW, SW>,
    packet: Packet<'static>,
) -> Result<()>
where
    CW: io::Write,
    SW: io::Write,
{
    match conn_context.stage {
        ConnectionStage::Handshake => {
            return Err(Error::InvalidPacket {
                id: packet.id(),
            });
        }
        ConnectionStage::Status => {
            status::handle_clientbound_packet(proxy_context, conn_context, packet)?;
        }
        ConnectionStage::Login => {
            conn_context.client.write_packet(packet)?;
        }
        ConnectionStage::Configuration => {
            conn_context.client.write_packet(packet)?;
        }
        ConnectionStage::Play => {
            conn_context.client.write_packet(packet)?;
        }
    }

    Ok(())
}

fn handle_serverbound_packet<CW, SW>(
    proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext<'_, CW, SW>,
    packet: Packet<'static>,
) -> Result<()>
where
    CW: io::Write,
    SW: io::Write,
{
    match conn_context.stage {
        ConnectionStage::Handshake => {
            handshake::handle_serverbound_packet(proxy_context, conn_context, packet)?;
        }
        ConnectionStage::Status => {
            status::handle_serverbound_packet(proxy_context, conn_context, packet)?;
        }
        ConnectionStage::Login => {
            conn_context.server.write_packet(packet)?;
        }
        ConnectionStage::Configuration => {
            conn_context.server.write_packet(packet)?;
        }
        ConnectionStage::Play => {
            conn_context.server.write_packet(packet)?;
        }
    }

    Ok(())
}
