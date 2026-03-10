use packet_io::{
    Packet,
    PacketId as _,
};
use protocol::status::StatusResponse;
use protocol::status::status_response::Player;
use protocol::types::TextComponent;
use tracing::debug;

use super::Status;
use crate::Direction;
use crate::context::{
    ConnectionContext,
    ConnectionStage,
    PlayerContext,
    ProxyContext,
};
use crate::error::Error;
use crate::state::ProxyState;
use crate::util::packet_ext::{
    FromPacket as _,
    ToPacket as _,
};

pub async fn status_handler(
    proxy_state: &ProxyState,
    proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    match conn_context.stage {
        ConnectionStage::Handshake => Ok(Status::Pass),
        ConnectionStage::Status => {
            handle_status(
                proxy_state,
                proxy_context,
                conn_context,
                player_context,
                direction,
                packet,
            )
            .await
        }
        ConnectionStage::Login => Ok(Status::Pass),
        ConnectionStage::Configuration => Ok(Status::Pass),
        ConnectionStage::Play => Ok(Status::Pass),
    }
}

async fn handle_status(
    proxy_state: &ProxyState,
    _proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    _player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    match (direction, packet.id()) {
        (Direction::Clientbound, StatusResponse::ID) => {
            let mut status_response = StatusResponse::from_packet(packet)?;
            debug!("Received: {status_response:?}");

            let players = proxy_state.get_players().await?;
            let players = players
                .values()
                .map(|player| Player {
                    id: *player.uuid.single(),
                    name: player.name.clone(),
                })
                .collect::<Vec<_>>();

            if let Some(resp_players) = &mut status_response.response.players {
                resp_players.online = players.len();
                resp_players.sample = Some(players);
            }

            status_response.response.description = Some(TextComponent {
                text: "A Minecraft Proxy".to_owned(),
                color: None,
                extra: Some(vec![TextComponent {
                    text: "\nproxied by minecraft-rs 🦀".to_owned(),
                    color: Some("#d34516".to_owned()),
                    extra: None,
                }]),
            });

            debug!("Sending: {status_response:?}");

            conn_context
                .client
                .write_packet(status_response.to_packet()?)
                .await?;

            Ok(Status::Continue)
        }
        _ => Ok(Status::Pass),
    }
}
