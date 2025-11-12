use std::io;

use crossbeam_channel::Receiver;

use crate::packet::{
    Packet,
    PacketWriter,
};

#[derive(Debug, Clone)]
pub struct ProxyContext {
    pub server_host: String,
    pub server_port: u16,
}

impl ProxyContext {
    pub fn new(
        server_host: String,
        server_port: u16,
    ) -> Self {
        Self {
            server_host,
            server_port,
        }
    }
}

pub struct ConnectionContext<'conn, CW, SW>
where
    CW: io::Write,
    SW: io::Write,
{
    pub rx_client: &'conn Receiver<Packet<'static>>,
    pub rx_server: &'conn Receiver<Packet<'static>>,
    pub client: &'conn mut PacketWriter<CW>,
    pub server: &'conn mut PacketWriter<SW>,
    pub stage: &'conn mut ConnectionStage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionStage {
    Handshake,
    Status,
    Login,
    Configuration,
    Play,
}

impl<'conn, CW, SW> ConnectionContext<'conn, CW, SW>
where
    CW: io::Write,
    SW: io::Write,
{
    pub fn new(
        rx_client: &'conn Receiver<Packet<'static>>,
        rx_server: &'conn Receiver<Packet<'static>>,
        client: &'conn mut PacketWriter<CW>,
        server: &'conn mut PacketWriter<SW>,
        stage: &'conn mut ConnectionStage,
    ) -> Self {
        Self {
            rx_client,
            rx_server,
            client,
            server,
            stage,
        }
    }
}
