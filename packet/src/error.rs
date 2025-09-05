use bytebuf::BufError;
use thiserror::Error;

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketError {
    #[error("Invalid packet ID: {0}")]
    InvalidId(i32),
    #[error("Packet data error: {0}")]
    Data(#[from] BufError),
}

pub type Result<T, E = PacketError> = core::result::Result<T, E>;
