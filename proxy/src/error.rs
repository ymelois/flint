use protocol::error::Error as ProtocolError;

pub type Result<T, E = Error> = core::result::Result<T, E>;

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Protocol error: {0}")]
    Protocol(#[from] ProtocolError),
    #[error("Invalid packet with id {id}")]
    InvalidPacket { id: i32 },
    #[error("Invalid intent with value {value}")]
    InvalidIntent { value: i32 },
}
