//! Backend server registry.

use std::net::SocketAddr;

use tokio::net::TcpStream;

use crate::config::Config;
use crate::connection::{
    Connection,
    Side,
};
use crate::error::Error;

/// Registry that holds backend server addresses and creates connections.
pub struct ServerRegistry {
    /// Proxy configuration.
    config: Config,
}

impl ServerRegistry {
    /// Returns the proxy configuration.
    pub fn config(&self) -> &Config { &self.config }

    /// Creates a new registry from the proxy configuration.
    pub fn new(config: Config) -> Self {
        Self {
            config,
        }
    }

    /// Connects to the default server address.
    ///
    /// # Errors
    ///
    /// Returns an error if the TCP connection or `TCP_NODELAY` setup fails.
    pub async fn connect_default(&self) -> Result<Connection, Error> {
        Self::connect(self.config.default_server().address).await
    }

    /// Connects to a given server address.
    async fn connect(addr: SocketAddr) -> Result<Connection, Error> {
        let stream = TcpStream::connect(&addr).await?;

        stream.set_nodelay(true)?;

        Ok(Connection::new(stream, addr, Side::Server))
    }
}
