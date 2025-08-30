use core::{
    error,
    fmt,
};
use std::io;

use codec::dec::DecodeError;
use codec::enc::EncodeError;

use crate::connection::ConnectionStage;

#[derive(Debug)]
pub enum Error {
    Context { context: String, error: Box<Error> },
    ThreadJoin,
    TcpStreamClone(io::Error),
    Decode(DecodeError),
    Encode(EncodeError),
    UnknownPacketId(i32),
    InvalidStage(ConnectionStage),
}

impl Error {
    #[must_use]
    pub fn context(
        self,
        context: impl Into<String>,
    ) -> Self {
        Self::Context {
            context: context.into(),
            error: Box::new(self),
        }
    }

    #[must_use]
    pub fn is_timeout(&self) -> bool {
        match self {
            Self::Context {
                error, ..
            } => error.is_timeout(),
            Self::Decode(err) => err.is_timeout(),
            _ => false,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            Self::Context {
                context,
                error,
            } => write!(f, "{context}: {error}"),
            Self::ThreadJoin => write!(f, "Thread join error"),
            Self::TcpStreamClone(err) => write!(f, "TCP stream clone error: {err}"),
            Self::Decode(err) => write!(f, "Decode error: {err}"),
            Self::Encode(err) => write!(f, "Encode error: {err}"),
            Self::UnknownPacketId(id) => write!(f, "Unknown packet ID: {id}"),
            Self::InvalidStage(stage) => write!(f, "Invalid stage: {stage:?}"),
        }
    }
}

impl error::Error for Error {}

impl From<DecodeError> for Error {
    fn from(err: DecodeError) -> Self { Self::Decode(err) }
}

impl From<EncodeError> for Error {
    fn from(err: EncodeError) -> Self { Self::Encode(err) }
}

pub trait ErrorContext {
    #[must_use]
    fn err_context(
        self,
        context: impl Into<String>,
    ) -> Self;
}

impl<T> ErrorContext for Result<T, Error> {
    fn err_context(
        self,
        context: impl Into<String>,
    ) -> Self {
        self.map_err(|err| err.context(context))
    }
}
