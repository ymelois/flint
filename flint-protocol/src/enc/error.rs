//! Encode Error module.

use std::io::Error as IoError;

/// Error which can occur when encoding.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] IoError),
}
