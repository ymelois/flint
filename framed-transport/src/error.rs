use std::io;

use bytebuf::BufError;
use packet::error::PacketError;
use thiserror::Error;

pub type Result<T, E = TransportError> = core::result::Result<T, E>;

#[derive(Error, Debug)]
pub enum TransportError {
    #[error("I/O error")]
    Io(std::io::Error),
    #[error("I/O timeout")]
    Timeout,
    #[error("Packet error: {0}")]
    Packet(#[from] PacketError),
    #[error("Packet data error: {0}")]
    Data(#[from] BufError),
    #[error("Malformed data")]
    Malformed,
    #[error("Negative length")]
    NegativeLength,
}

impl From<io::Error> for TransportError {
    fn from(value: io::Error) -> Self {
        match value.kind() {
            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => TransportError::Timeout,
            _ => TransportError::Io(value),
        }
    }
}
