//! Client session and listener.

use std::ops::{
    Deref,
    DerefMut,
};

use flint_protocol::types::GameProfile;
use tokio::net::TcpListener;

use crate::connection::{
    Connection,
    Side,
};
use crate::error::Error;

/// An authenticated client session, pairing a connection with a game profile.
pub struct ClientSession {
    /// Underlying connection to the client.
    connection: Connection,
    /// Authenticated player profile obtained during login.
    pub game_profile: GameProfile,
    /// Whether this client connected via a transfer from another server.
    pub _transferred: bool,
}

impl ClientSession {
    /// Creates a new session from a connection and an authenticated game
    /// profile.
    pub fn new(
        connection: Connection,
        game_profile: GameProfile,
        transferred: bool,
    ) -> Self {
        Self {
            connection,
            game_profile,
            _transferred: transferred,
        }
    }
}

impl Deref for ClientSession {
    type Target = Connection;

    fn deref(&self) -> &Self::Target { &self.connection }
}

impl DerefMut for ClientSession {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.connection }
}

/// Listener that accepts incoming connections as client [`Connection`]s.
pub trait ClientListener {
    /// Accepts a new incoming client connection from this listener.
    async fn accept_client(&self) -> Result<Connection, Error>;
}

impl ClientListener for TcpListener {
    async fn accept_client(&self) -> Result<Connection, Error> {
        let (stream, addr) = self.accept().await?;

        stream.set_nodelay(true)?;

        Ok(Connection::new(stream, addr, Side::Client))
    }
}
