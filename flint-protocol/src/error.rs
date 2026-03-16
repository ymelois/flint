//! Protocol-level error types.

use std::io::Error as IoError;
use std::str::Utf8Error;
use std::string::FromUtf8Error;

/// Errors that can occur during protocol encoding, decoding, or framing.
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

    /// Bounding value exceeded.
    #[error("Bounding value exceeded max of {max}, got {value}")]
    BoundingExceeded {
        /// Expected maximum value.
        max: usize,
        /// Exceeding value.
        value: usize,
    },

    /// Invalid Variable-integer.
    #[error("Invalid Variable-integer")]
    InvalidVarInt,

    /// Utf-8 decoding error.
    #[error("Utf-8 decoding error: {0}")]
    Utf8(#[from] Utf8Error),

    /// Encountered an unexpected value.
    #[error("Unexpected value: {reason}")]
    UnexpectedValue {
        /// Human-readable description of the unexpected value.
        reason: String,
    },

    /// JSON serialization or deserialization error.
    #[error("Invalid JSON")]
    InvalidJson(#[from] serde_json::Error),
}

impl From<FromUtf8Error> for Error {
    fn from(err: FromUtf8Error) -> Self { Self::Utf8(err.utf8_error()) }
}
