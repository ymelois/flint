//! Error module.

use std::io::Error as IoError;

use crate::config::Error as ConfigError;

/// Error which can occur at the proxy level.
#[derive(thiserror::Error, Debug)]
pub enum Error {
    /// I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] IoError),

    /// Configuration error.
    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),
}
