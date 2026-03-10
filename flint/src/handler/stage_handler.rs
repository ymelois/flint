use packet_io::{
    Packet,
    PacketId as _,
};
use protocol::configuration::ServerboundFinishConfiguration;
use protocol::handshake::{
    Handshake,
    Intent,
};
use protocol::login::LoginAcknowledged;
use protocol::play::ConfigurationAcknowledged;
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

pub async fn stage_handler(
    _proxy_state: &ProxyState,
    proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    match conn_context.stage {
        ConnectionStage::Handshake => {
            handle_handshake(
                proxy_context,
                conn_context,
                player_context,
                direction,
                packet,
            )
            .await
        }
        ConnectionStage::Status => Ok(Status::Pass),
        ConnectionStage::Login => {
            handle_login(
                proxy_context,
                conn_context,
                player_context,
                direction,
                packet,
            )
            .await
        }
        ConnectionStage::Configuration => {
            handle_configuration(
                proxy_context,
                conn_context,
                player_context,
                direction,
                packet,
            )
            .await
        }
        ConnectionStage::Play => {
            handle_play(
                proxy_context,
                conn_context,
                player_context,
                direction,
                packet,
            )
            .await
        }
    }
}

async fn handle_handshake(
    proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    _player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    if direction == Direction::Clientbound {
        return Ok(Status::Pass);
    }

    match packet.id() {
        Handshake::ID => {
            let mut handshake = Handshake::from_packet(packet)?;
            debug!("Received: {handshake:?}");

            handshake
                .server_address
                .clone_from(&proxy_context.server_host);
            handshake.server_port = proxy_context.server_port;
            debug!("Sending: {handshake:?}");

            conn_context
                .server
                .write_packet(handshake.to_packet()?)
                .await?;

            match handshake.intent {
                Intent::Status => {
                    conn_context.stage = ConnectionStage::Status;
                }
                Intent::Login => {
                    conn_context.stage = ConnectionStage::Login;
                }
                Intent::Transfer => {
                    // after a transfer command from the Configuration or Play state,
                    // we should receive a handshake with the Transfer intent,
                    // and then a login packet
                    conn_context.stage = ConnectionStage::Login;
                }
            }

            Ok(Status::Continue)
        }
        _ => Ok(Status::Pass),
    }
}

async fn handle_login(
    _proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    _player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    if direction == Direction::Clientbound {
        return Ok(Status::Pass);
    }

    match packet.id() {
        LoginAcknowledged::ID => {
            let login_acknowledged = LoginAcknowledged::from_packet(packet)?;
            debug!("Received: {login_acknowledged:?}");

            conn_context.server.write_packet(packet).await?;

            conn_context.stage = ConnectionStage::Configuration;

            Ok(Status::Continue)
        }
        _ => Ok(Status::Pass),
    }
}

async fn handle_configuration(
    _proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    _player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    match (direction, packet.id()) {
        (Direction::Serverbound, ServerboundFinishConfiguration::ID) => {
            let serverbound_finish_configuration =
                ServerboundFinishConfiguration::from_packet(packet)?;
            debug!("Received: {serverbound_finish_configuration:?}");

            conn_context.server.write_packet(packet).await?;

            conn_context.stage = ConnectionStage::Play;

            Ok(Status::Continue)
        }
        _ => Ok(Status::Pass),
    }
}

async fn handle_play(
    _proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    _player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    match (direction, packet.id()) {
        (Direction::Serverbound, ConfigurationAcknowledged::ID) => {
            let configuration_acknowledged = ConfigurationAcknowledged::from_packet(packet)?;
            debug!("Received {configuration_acknowledged:?}");

            conn_context.server.write_packet(packet).await?;

            conn_context.stage = ConnectionStage::Configuration;

            Ok(Status::Continue)
        }
        _ => Ok(Status::Pass),
    }
}
