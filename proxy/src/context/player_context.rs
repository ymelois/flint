use protocol::login::login_finished::Property;
use uuid::Uuid;

use crate::error::{
    Error,
    Result,
};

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
