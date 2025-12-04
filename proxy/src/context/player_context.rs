use std::hash::{
    Hash,
    Hasher,
};
use std::sync::Arc;

use protocol::login::login_finished::Property;
use uuid::Uuid;

use crate::error::{
    Error,
    Result,
};

#[derive(Debug)]
pub struct PlayerContext {
    pub player: Option<Arc<Player>>,
}

#[derive(Debug)]
pub struct Player {
    pub name: String,
    pub uuid: PlayerUuid,
    pub properties: Vec<Property>,
}

#[derive(Debug, Clone, Copy)]
pub enum PlayerUuid {
    Online {
        online_uuid: Uuid,
        offline_uuid: Uuid,
    },
    Offline {
        offline_uuid: Uuid,
    },
}

impl PlayerContext {
    pub fn player(&self) -> Result<&Player> {
        self.player
            .as_ref()
            .map(Arc::as_ref)
            .ok_or(Error::UninitializedPlayerData)
    }
}

impl PlayerUuid {
    /// Returns the UUID of the player.
    ///
    /// If the player is online, returns the online UUID.
    /// If the player is offline, returns the offline UUID.
    pub fn single(&self) -> &Uuid {
        match self {
            PlayerUuid::Online {
                online_uuid, ..
            } => online_uuid,
            PlayerUuid::Offline {
                offline_uuid,
            } => offline_uuid,
        }
    }
}

// Make online uuid match the offline uuid
impl PartialEq for PlayerUuid {
    fn eq(
        &self,
        other: &Self,
    ) -> bool {
        let self_uuid = match self {
            PlayerUuid::Online {
                offline_uuid, ..
            } => offline_uuid,
            PlayerUuid::Offline {
                offline_uuid,
            } => offline_uuid,
        };

        let other_uuid = match other {
            PlayerUuid::Online {
                offline_uuid, ..
            } => offline_uuid,
            PlayerUuid::Offline {
                offline_uuid,
            } => offline_uuid,
        };

        self_uuid == other_uuid
    }
}

impl Eq for PlayerUuid {}

// Make online uuid match the offline uuid
impl Hash for PlayerUuid {
    fn hash<H: Hasher>(
        &self,
        state: &mut H,
    ) {
        match self {
            PlayerUuid::Online {
                offline_uuid, ..
            } => {
                offline_uuid.hash(state);
            }
            PlayerUuid::Offline {
                offline_uuid,
            } => offline_uuid.hash(state),
        }
    }
}
