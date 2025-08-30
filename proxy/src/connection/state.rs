use alloc::sync::Arc;
use core::sync::atomic::{
    AtomicI32,
    AtomicU8,
    Ordering,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionStage {
    Handshake = 0,
    Status = 1,
    Login = 2,
    Configuration = 3,
    Play = 4,
    End = 5,
}

#[derive(Debug)]
pub struct ConnectionState {
    stage: Arc<AtomicU8>,
    packet_min_compression: Arc<AtomicI32>,
}

impl Default for ConnectionState {
    fn default() -> Self {
        Self {
            stage: Arc::new(AtomicU8::new(ConnectionStage::Handshake as u8)),
            packet_min_compression: Arc::new(AtomicI32::new(-1)),
        }
    }
}

impl Clone for ConnectionState {
    fn clone(&self) -> Self {
        Self {
            stage: Arc::clone(&self.stage),
            packet_min_compression: Arc::clone(&self.packet_min_compression),
        }
    }
}

impl ConnectionState {
    pub fn stage(&self) -> ConnectionStage {
        match self.stage.load(Ordering::Relaxed) {
            0 => ConnectionStage::Handshake,
            1 => ConnectionStage::Status,
            2 => ConnectionStage::Login,
            3 => ConnectionStage::Configuration,
            4 => ConnectionStage::Play,
            5 => ConnectionStage::End,
            _ => unreachable!(),
        }
    }

    pub fn set_stage(
        &self,
        stage: ConnectionStage,
    ) {
        self.stage.store(stage as u8, Ordering::Relaxed);
    }

    pub fn packet_min_compression(&self) -> &AtomicI32 { self.packet_min_compression.as_ref() }

    pub fn set_packet_min_compression(
        &self,
        min_compression: i32,
    ) {
        self.packet_min_compression
            .store(min_compression, Ordering::Relaxed);
    }
}
