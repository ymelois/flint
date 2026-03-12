//! Client connection for the proxy.

use std::io::Error as IoError;
use std::net::SocketAddr;

use tokio::net::{
    TcpListener,
    TcpStream,
};

/// Error which can occur on the client connection.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Connection error.
    #[error("Connection error: {0}")]
    Connection(IoError),

    /// Stream setting `TCP_NODELAY` error.
    #[error("Stream setting TCP_NODELAY error: {0}")]
    StreamNodelay(IoError),
}

/// A client session connected to the proxy.
pub struct ClientSession {
    /// TCP stream of the client connection.
    pub stream: TcpStream,
    /// Client address.
    pub addr: SocketAddr,
}

/// Specialized listener for `TcpListener`.
pub trait ClientListener {
    /// Client session.
    type Session;

    /// Accepts a new incoming client connection from this listener.
    async fn accept_client(&self) -> Result<Self::Session, Error>;
}

impl ClientListener for TcpListener {
    type Session = ClientSession;

    async fn accept_client(&self) -> Result<Self::Session, Error> {
        let (stream, addr) = self.accept().await.map_err(Error::Connection)?;

        stream.set_nodelay(true).map_err(Error::StreamNodelay)?;

        Ok(ClientSession {
            stream,
            addr,
        })
    }
}
