//! Minecraft protocol implementation for the Flint proxy.
//!
//! Provides packet codec, serialization primitives, and packet definitions
//! for all protocol states (handshake, status, login, configuration, play).

pub mod configuration;
pub mod handshake;
pub mod login;
pub mod status;

pub mod codec;
pub mod dec;
pub mod enc;
pub mod error;
pub mod types;

/// Direction of packet flow relative to the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Packets travelling from the server to the client.
    Clientbound,
    /// Packets travelling from the client to the server.
    Serverbound,
}
