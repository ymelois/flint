use key_exchange::KeyExchange;
use protocol::login::login_finished::Property;
use uuid::Uuid;

use crate::PacketDuplex;
use crate::error::{
    Error,
    Result,
};

#[derive(Debug)]
pub struct ProxyContext {
    pub server_host: String,
    pub server_port: u16,
    pub server_addr: String,
    pub rsa: KeyExchange,
    pub verify_token: [u8; 4],
}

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

#[derive(Debug)]
pub struct PlayerContext {
    pub name: Option<String>,
    pub online_uuid: Option<Uuid>,
    pub offline_uuid: Option<Uuid>,
    pub properties: Option<Vec<Property>>,
}

impl PlayerContext {
    pub fn name(&self) -> Result<&str> {
        self.name.as_deref().ok_or(Error::UninitializedPlayerData)
    }

    pub fn online_uuid(&self) -> Result<Uuid> {
        self.online_uuid.ok_or(Error::UninitializedPlayerData)
    }

    pub fn offline_uuid(&self) -> Result<Uuid> {
        self.offline_uuid.ok_or(Error::UninitializedPlayerData)
    }

    pub fn properties(&mut self) -> Result<&mut Vec<Property>> {
        self.properties
            .as_mut()
            .ok_or(Error::UninitializedPlayerData)
    }
}
