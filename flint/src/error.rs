//! Error module.

use std::io::Error as IoError;

use flint_protocol::dec::Error as ProtocolDecodeError;
use flint_protocol::enc::Error as ProtocolEncodeError;

use crate::config::Error as ConfigError;
use crate::server::Error as ServerError;

/// Error which can occur at the proxy level.
#[derive(thiserror::Error, Debug)]
pub enum Error {
    /// I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] IoError),

    /// Configuration error.
    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),

    /// Server error.
    #[error("Server error: {0}")]
    Server(#[from] ServerError),

    /// Protocol decode error.
    #[error("Protocol decode error: {0}")]
    ProtocolDecode(#[from] ProtocolDecodeError),

    /// Protocol encode error.
    #[error("Protocol encode error: {0}")]
    ProtocolEncode(#[from] ProtocolEncodeError),
}
