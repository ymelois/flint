pub type Result<T, E = Error> = core::result::Result<T, E>;

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("{0}")]
    Message(String),
    #[error("Unexpected end of input")]
    UnexpectedEnd,
    #[error("Invalid varint")]
    InvalidVarint,
    #[error("Invalid varlong")]
    InvalidVarlong,
    #[error("Negative length")]
    NegativeLength,
    #[error("Invalid UTF-8")]
    InvalidUtf8,
}

impl Error {
    #[must_use]
    pub fn custom<S: AsRef<str>>(message: S) -> Self { Error::Message(message.as_ref().to_owned()) }
}
