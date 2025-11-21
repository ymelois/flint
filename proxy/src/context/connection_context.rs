use crate::util::packet_ext::PacketDuplex;

#[derive(Debug)]
pub struct ConnectionContext {
    pub client: PacketDuplex,
    pub server: PacketDuplex,
    pub stage: ConnectionStage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionStage {
    Handshake,
    Status,
    Login,
    Configuration,
    Play,
}
