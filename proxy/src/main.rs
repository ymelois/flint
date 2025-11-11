mod cli;
mod frame;
mod packet;
mod util;

use std::net::{
    TcpListener,
    TcpStream,
};
use std::thread;

use clap::Parser as _;
use crossbeam_channel::{
    Sender,
    select,
    unbounded,
};
use crypto_stream::CryptoReader;
use log::{
    debug,
    error,
    info,
    trace,
};

use crate::cli::Cli;
use crate::packet::{
    Packet,
    PacketReader,
    PacketWriter,
};

macro_rules! unwrap_or {
    ($action:expr, $result:expr) => {
        match $result {
            Ok(value) => value,
            Err(err) => {
                error!("Unexpected error: {err}");
                $action;
            }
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

    let listener = TcpListener::bind(proxy_addr).expect("Failed to bind to proxy address");

    for client in listener.incoming() {
        let client = unwrap_or!(continue, client);

        if let Ok(client_addr) = client.peer_addr() {
            info!("Accepted client connection from {client_addr}",);
        }

        let server = unwrap_or!(continue, TcpStream::connect(&server_addr));

        unwrap_or!(continue, client.set_nodelay(true));
        unwrap_or!(continue, server.set_nodelay(true));

        let (tx_client, rx_client) = unbounded::<Packet>();
        let (tx_server, rx_server) = unbounded::<Packet>();

        let client_read = unwrap_or!(continue, client.try_clone());
        let server_read = unwrap_or!(continue, server.try_clone());

        let client_reader = spawn_reader(client_read, tx_client);
        let server_reader = spawn_reader(server_read, tx_server);

        thread::spawn(move || {
            let mut client_write = PacketWriter::new(client);
            let mut server_write = PacketWriter::new(server);

            loop {
                select! {
                    recv(rx_client) -> r => {
                        let packet = unwrap_or!(break, r);
                        trace!("Received frame from client");
                        debug!("Serverbound: {packet:?}");
                        unwrap_or!(break, server_write.write_packet(&packet));
                    },
                    recv(rx_server) -> r => {
                        let packet = unwrap_or!(break, r);
                        trace!("Received frame from server");
                        debug!("Clientbound: {packet:?}");
                        unwrap_or!(break, client_write.write_packet(&packet));
                    },
                };
            }

            _ = client_reader.join();
            _ = server_reader.join();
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
