use key_exchange::KeyExchange;
use protocol::login::login_finished::Property;
use uuid::Uuid;

use crate::PacketConnection;
use crate::error::{
    Error,
    Result,
};

#[derive(Debug)]
pub struct ProxyContext {
    pub server_host: String,
    pub server_port: u16,
    pub rsa: KeyExchange,
    pub verify_token: [u8; 4],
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
