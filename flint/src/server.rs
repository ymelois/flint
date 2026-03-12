//! Server connection for the proxy.

use std::io::Error as IoError;
use std::net::SocketAddr;

use tokio::net::TcpStream;

use crate::config::Config;

/// Error which can occur on the server connection.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Connection error.
    #[error("Connection error: {0}")]
    Connection(IoError),

    /// Stream setting `TCP_NODELAY` error.
    #[error("Stream setting TCP_NODELAY error: {0}")]
    StreamNodelay(IoError),
}

/// A server connection with the proxy.
pub struct ServerConnection {
    /// TCP stream of the server connection.
    pub stream: TcpStream,
    /// Server address.
    pub _addr: SocketAddr,
}

/// Server registry used to create connections with backends.
pub struct ServerRegistry {
    /// Proxy configuration.
    config: Config,
}

impl ServerRegistry {
    /// Creates a new registry.
    pub fn new(config: Config) -> Self {
        Self {
            config,
        }
    }

    /// Connect to the default server address.
    pub async fn connect_default(&self) -> Result<ServerConnection, Error> {
        Self::connect(self.config.default_server().address).await
    }

    /// Connect to a given server address.
    async fn connect(addr: SocketAddr) -> Result<ServerConnection, Error> {
        let stream = TcpStream::connect(&addr).await.map_err(Error::Connection)?;

        stream.set_nodelay(true).map_err(Error::StreamNodelay)?;

        Ok(ServerConnection {
            stream,
            _addr: addr,
        })
    }
}
