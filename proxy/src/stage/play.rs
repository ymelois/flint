use protocol::play::player_info_update::PlayerAction;
use protocol::play::{
    ChatSessionUpdate,
    ConfigurationAcknowledged,
    PlayerInfoUpdate,
};
use tracing::debug;

use crate::context::{
    ConnectionContext,
    ConnectionStage,
    PlayerContext,
    ProxyContext,
};
use crate::error::{
    Error,
    Result,
};
use crate::packet::{
    FromPacket as _,
    Packet,
    PacketId as _,
    ToPacket as _,
};

impl_packet!(PlayerInfoUpdate[ID = 0x3F]);

pub async fn handle_clientbound_packet(
    _proxy_context: &ProxyContext,
    conn_context: ConnectionContext<'_>,
    player_context: &mut PlayerContext,
    packet: &Packet<'static>,
) -> Result<()> {
    match packet.id() {
        // 0x3F player_info_update
        PlayerInfoUpdate::ID => {
            let mut player_info_update = PlayerInfoUpdate::from_packet(packet)?;
            debug!("Received {player_info_update:?}");

            let player_offline_uuid = player_context.offline_uuid()?;
            let player_online_uuid = player_context.online_uuid()?;
            let player_properties = player_context.properties()?;

            for player in &mut player_info_update.players {
                if player.uuid == player_offline_uuid {
                    player.uuid = player_online_uuid;

                    for action in &mut player.actions {
                        if let PlayerAction::AddPlayer {
                            property, ..
                        } = action
                        {
                            property.extend_from_slice(player_properties);
                        }
                    }
                }
            }
            debug!("Sending: {player_info_update:?}");

            conn_context
                .client
                .write_packet(player_info_update.to_packet())
                .await?;
        }
        ..=0x85 => {
            conn_context.client.write_packet(packet).await?;
        }
        _ => {
            return Err(Error::InvalidPacket {
                id: packet.id(),
            });
        }
    }

    Ok(())
}

impl_packet!(ChatSessionUpdate[ID = 0x09]);
impl_packet!(ConfigurationAcknowledged[ID = 0x0F]);

pub async fn handle_serverbound_packet(
    _proxy_context: &ProxyContext,
    conn_context: ConnectionContext<'_>,
    _player_context: &mut PlayerContext,
    packet: &Packet<'static>,
) -> Result<()> {
    match packet.id() {
        ChatSessionUpdate::ID => {
            let chat_session_update = ChatSessionUpdate::from_packet(packet)?;
            debug!("Received {chat_session_update:?}");

            // TODO: Implement chat session update

            // Skip sending packet to work around
            // "Invalid signature for profile public key"
            // error the client would received
        }
        ConfigurationAcknowledged::ID => {
            let configuration_acknowledged = ConfigurationAcknowledged::from_packet(packet)?;
            debug!("Received {configuration_acknowledged:?}");

            conn_context.server.write_packet(packet).await?;

            *conn_context.stage = ConnectionStage::Configuration;
        }
        ..=0x41 => {
            conn_context.server.write_packet(packet).await?;
        }
        _ => {
            return Err(Error::InvalidPacket {
                id: packet.id(),
            });
        }
    }

    Ok(())
}
