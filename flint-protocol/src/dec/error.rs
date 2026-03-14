//! Decode Error module.

use std::io::Error as IoError;

/// Error which can occur when decoding.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] IoError),

    /// Not enough bytes.
    #[error("Not enough bytes: requested {requested}, available {available}")]
    Incomplete {
        /// Number of bytes requested.
        requested: usize,
        /// Number of bytes available.
        available: usize,
    },

    /// Bounding length exceeded.
    #[error("Bounding length exceeded max of {max}, got {len}")]
    BoundingExceeded {
        /// Expected maximum length.
        max: usize,
        /// Exceeding length.
        len: usize,
    },

    /// Invalid Variable-integer.
    #[error("Invalid Variable-integer")]
    InvalidVarInt,
}
