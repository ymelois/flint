use std::io;

use crossbeam_channel::Receiver;

use crate::packet::{
    Packet,
    PacketWriter,
};

pub struct ConnectionContext<'context, CW, SW>
where
    CW: io::Write,
    SW: io::Write,
{
    pub rx_client: &'context Receiver<Packet<'static>>,
    pub rx_server: &'context Receiver<Packet<'static>>,
    pub client_write: &'context mut PacketWriter<CW>,
    pub server_write: &'context mut PacketWriter<SW>,
    pub stage: &'context mut ConnectionStage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionStage {
    Handshake,
    Status,
    Login,
    Configuration,
    Play,
}

impl<'context, CW, SW> ConnectionContext<'context, CW, SW>
where
    CW: io::Write,
    SW: io::Write,
{
    pub fn new(
        rx_client: &'context Receiver<Packet<'static>>,
        rx_server: &'context Receiver<Packet<'static>>,
        client_write: &'context mut PacketWriter<CW>,
        server_write: &'context mut PacketWriter<SW>,
        stage: &'context mut ConnectionStage,
    ) -> Self {
        Self {
            rx_client,
            rx_server,
            client_write,
            server_write,
            stage,
        }
    }
}
