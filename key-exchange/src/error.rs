use thiserror::Error;

pub type Result<T, E = Error> = core::result::Result<T, E>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("rsa error: {0}")]
    Rsa(#[from] rsa::errors::Error),
    #[error("spki error: {0}")]
    Spki(#[from] rsa::pkcs8::spki::Error),
    #[error("invalid length")]
    InvalidLength,
}
