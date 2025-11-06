use alloc::sync::Arc;

use key_exchange::KeyExchange;
use parking_lot::RwLock;
use protocol::types::{
    Property,
    Uuid,
};

#[derive(Debug)]
pub struct SharedConnectionState {
    state: Arc<RwLock<ConnectionState>>,
}

#[derive(Debug)]
struct ConnectionState {
    server_host: Arc<str>,
    server_port: u16,
    stage: ConnectionStage,
    key_exchange: Arc<KeyExchange>,
    verify_token: [u8; 4],
    player_data: Option<PlayerData>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionStage {
    Handshake,
    Status,
    Login,
    Configuration,
    Play,
    End,
}

#[derive(Debug)]
pub struct PlayerData {
    pub _name: String,
    pub online_uuid: Uuid,
    pub offline_uuid: Uuid,
    pub properties: Vec<Property>,
}

impl SharedConnectionState {
    pub fn new(
        server_host: String,
        server_port: u16,
        key_exchange: Arc<KeyExchange>,
    ) -> Self {
        Self {
            state: Arc::new(RwLock::new(ConnectionState {
                server_host: Arc::from(server_host),
                server_port,
                stage: ConnectionStage::Handshake,
                key_exchange,
                verify_token: crate::util::generate_verify_token(),
                player_data: None,
            })),
        }
    }

    pub fn server_host(&self) -> Arc<str> { Arc::clone(&self.state.read().server_host) }

    pub fn server_port(&self) -> u16 { self.state.read().server_port }

    pub fn stage(&self) -> ConnectionStage { self.state.read().stage }

    pub fn set_stage(
        &self,
        stage: ConnectionStage,
    ) {
        self.state.write().stage = stage;
    }

    pub fn key_exchange(&self) -> Arc<KeyExchange> { Arc::clone(&self.state.read().key_exchange) }

    pub fn verify_token(&self) -> [u8; 4] { self.state.read().verify_token }

    pub fn init_player_data(
        &self,
        name: String,
        uuid: Uuid,
        properties: Vec<Property>,
    ) {
        let offline_uuid = crate::util::calc_offline_uuid(&name);

        self.state.write().player_data = Some(PlayerData {
            _name: name,
            online_uuid: uuid,
            offline_uuid,
            properties,
        });
    }

    pub fn with_player_data<T>(
        &self,
        f: impl FnOnce(&PlayerData) -> T,
    ) -> Option<T> {
        self.state.read().player_data.as_ref().map(f)
    }
}

impl Clone for SharedConnectionState {
    fn clone(&self) -> Self {
        Self {
            state: Arc::clone(&self.state),
        }
    }
}
