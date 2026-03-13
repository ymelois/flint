//! Error module.

use std::io::Error as IoError;

use crate::client::Error as ClientError;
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

    /// Client error.
    #[error("Client error: {0}")]
    Client(#[from] ClientError),

    /// Server error.
    #[error("Server error: {0}")]
    Server(#[from] ServerError),
}
