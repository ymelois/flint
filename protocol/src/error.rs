use std::fmt;

use serde::{
    de,
    ser,
};

pub type Result<T, E = Error> = core::result::Result<T, E>;

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("{0}")]
    Message(String),
    #[error("Unexpected end of input")]
    UnexpectedEnd,
    #[error("Invalid varint")]
    InvalidVarint,
    #[error("Negative length")]
    NegativeLength,
    #[error("Invalid UTF-8")]
    InvalidUtf8,
}

impl de::Error for Error {
    fn custom<T>(msg: T) -> Self
    where
        T: fmt::Display,
    {
        Error::Message(msg.to_string())
    }
}

impl ser::Error for Error {
    fn custom<T>(msg: T) -> Self
    where
        T: fmt::Display,
    {
        Error::Message(msg.to_string())
    }
}
