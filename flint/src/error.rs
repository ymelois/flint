//! Error module.

use std::io::Error as IoError;

/// Error which can occur at the proxy level.
#[derive(thiserror::Error, Debug)]
pub enum Error {
    /// I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] IoError),
}
