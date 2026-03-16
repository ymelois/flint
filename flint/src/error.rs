//! Proxy-level error types.

use std::io::Error as IoError;

use flint_protocol::error::Error as ProtocolError;
use toml::de::Error as TomlError;

/// Errors that can occur at the proxy level.
#[derive(thiserror::Error, Debug)]
pub enum Error {
    /// I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] IoError),

    /// Configuration file parsing error.
    #[error("Configuration error: {0}")]
    Config(#[from] TomlError),

    /// Protocol error during encoding or decoding.
    #[error("Protocol error: {0}")]
    Protocol(#[from] ProtocolError),

    /// The remote end closed the connection.
    #[error("Stream closed")]
    StreamClosed,

    /// The backend server has online-mode enabled.
    #[error("Backend server has online-mode enabled")]
    BackendOnlineMode,
}
