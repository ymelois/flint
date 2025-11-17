use key_exchange::error::Error as KeyExchangeError;
use protocol::error::Error as ProtocolError;

pub type Result<T, E = Error> = core::result::Result<T, E>;

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Http error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Protocol error: {0}")]
    Protocol(#[from] ProtocolError),
    #[error("Invalid packet with id {id}")]
    InvalidPacket { id: i32 },
    #[error("Invalid packet id {0}")]
    InvalidPacketId(i32),
    #[error("Key exchange error: {0}")]
    KeyExchange(#[from] KeyExchangeError),
    #[error("Verify token mismatch, got {got:?}, expected {expected:?}")]
    VerifyTokenMismatch { got: [u8; 4], expected: [u8; 4] },
    #[error("Mojang session server error: {message}")]
    SessionServer { message: String },
    #[error("Uninitialized Player data")]
    UninitializedPlayerData,
}
