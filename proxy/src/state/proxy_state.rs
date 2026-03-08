use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::{
    mpsc,
    oneshot,
};

use crate::context::{
    Player,
    PlayerUuid,
};
use crate::error::Error;

#[derive(Debug)]
pub struct ProxyState {
    pub commands_tx: mpsc::UnboundedSender<Command>,
}

#[derive(Debug)]
pub enum Command {
    AddPlayer(Arc<Player>),
    RemovePlayer(PlayerUuid),
    GetPlayers(oneshot::Sender<HashMap<PlayerUuid, Arc<Player>>>),
}

impl ProxyState {
    /// Send a command to the proxy state.
    ///
    /// # Errors
    ///
    /// Returns an error if the channel is closed.
    fn send_command(
        &self,
        command: Command,
    ) -> Result<(), Error> {
        self.commands_tx
            .send(command)
            .map_err(|_| Error::ChannelClosed)
    }

    /// Add a player to the proxy state.
    ///
    /// # Errors
    ///
    /// Returns an error if the channel is closed.
    pub fn add_player(
        &self,
        player: Arc<Player>,
    ) -> Result<(), Error> {
        self.send_command(Command::AddPlayer(player))
    }

    /// Remove a player from the proxy state.
    ///
    /// # Errors
    ///
    /// Returns an error if the channel is closed.
    pub fn remove_player(
        &self,
        uuid: PlayerUuid,
    ) -> Result<(), Error> {
        self.send_command(Command::RemovePlayer(uuid))
    }

    /// Get the map of all players in the proxy state.
    ///
    /// # Errors
    ///
    /// Returns an error if the channel is closed.
    pub async fn get_players(&self) -> Result<HashMap<PlayerUuid, Arc<Player>>, Error> {
        let (tx, rx) = oneshot::channel();
        self.send_command(Command::GetPlayers(tx))?;
        rx.await.map_err(|_| Error::ChannelClosed)
    }
}
