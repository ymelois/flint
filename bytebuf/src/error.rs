use thiserror::Error;

pub type Result<T, E = BufError> = core::result::Result<T, E>;

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufError {
    #[error("End of buffer")]
    Eof,
    #[error("Malformed data")]
    Malformed,
    #[error("Negative length")]
    NegativeLength,
    #[error("Invalid UTF-8")]
    InvalidUtf8,
    #[error("Invalid JSON")]
    InvalidJson,
    #[error("Invalid variant")]
    InvalidVariant,
    #[error("Unexpected length: {0}")]
    UnexpectedLength(usize),
}
