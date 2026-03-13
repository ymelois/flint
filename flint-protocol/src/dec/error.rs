//! Decode Error module.

use std::io::Error as IoError;

/// Error which can occur when decoding.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] IoError),

    /// Invalid Variable-integer.
    #[error("Invalid Variable-integer")]
    InvalidVarInt,
}
