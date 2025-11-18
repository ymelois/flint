use crate::PacketConnection;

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

pub struct ConnectionContext<'conn> {
    pub client: &'conn mut PacketConnection,
    pub server: &'conn mut PacketConnection,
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

impl<'conn> ConnectionContext<'conn> {
    pub fn new(
        client: &'conn mut PacketConnection,
        server: &'conn mut PacketConnection,
        stage: &'conn mut ConnectionStage,
    ) -> Self {
        Self {
            client,
            server,
            stage,
        }
    }
}
