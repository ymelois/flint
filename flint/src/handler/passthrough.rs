use packet_io::Packet;
use tracing::error;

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

pub async fn passthrough(
    _proxy_state: &ProxyState,
    proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    match conn_context.stage {
        ConnectionStage::Handshake => {
            handshake_passthrough(
                proxy_context,
                conn_context,
                player_context,
                direction,
                packet,
            )
            .await
        }
        ConnectionStage::Status => {
            status_passthrough(
                proxy_context,
                conn_context,
                player_context,
                direction,
                packet,
            )
            .await
        }
        ConnectionStage::Login => {
            login_passthrough(
                proxy_context,
                conn_context,
                player_context,
                direction,
                packet,
            )
            .await
        }
        ConnectionStage::Configuration => {
            configuration_passthrough(
                proxy_context,
                conn_context,
                player_context,
                direction,
                packet,
            )
            .await
        }
        ConnectionStage::Play => {
            play_passthrough(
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

async fn handshake_passthrough(
    _proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    _player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    match (direction, packet.id()) {
        (Direction::Clientbound, id) => {
            error!("Received clientbound packet in handshake stage: {packet:?}");
            Err(Error::InvalidPacket {
                id,
            })
        }
        (Direction::Serverbound, 0x00) => {
            conn_context.server.write_packet(packet).await?;
            Ok(Status::Continue)
        }
        (Direction::Serverbound, id) => {
            error!(
                "Received unexpected serverbound handshake packet: {:?}",
                packet
            );
            Err(Error::InvalidPacket {
                id,
            })
        }
    }
}

async fn status_passthrough(
    _proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    _player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    match (direction, packet.id()) {
        (Direction::Clientbound, 0x00..=0x01) => {
            conn_context.client.write_packet(packet).await?;
            Ok(Status::Continue)
        }
        (Direction::Clientbound, _) => {
            error!(
                "Received unexpected clientbound status packet: {:?}",
                packet
            );
            Err(Error::InvalidPacket {
                id: packet.id(),
            })
        }
        (Direction::Serverbound, 0x00..=0x01) => {
            conn_context.server.write_packet(packet).await?;
            Ok(Status::Continue)
        }
        (Direction::Serverbound, _) => {
            error!(
                "Received unexpected serverbound status packet: {:?}",
                packet
            );
            Err(Error::InvalidPacket {
                id: packet.id(),
            })
        }
    }
}

async fn login_passthrough(
    _proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    _player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    match (direction, packet.id()) {
        (Direction::Clientbound, 0x00..=0x05) => {
            conn_context.client.write_packet(packet).await?;
            Ok(Status::Continue)
        }
        (Direction::Clientbound, _) => {
            error!("Received unexpected clientbound login packet: {:?}", packet);
            Err(Error::InvalidPacket {
                id: packet.id(),
            })
        }
        (Direction::Serverbound, 0x00..=0x04) => {
            conn_context.server.write_packet(packet).await?;
            Ok(Status::Continue)
        }
        (Direction::Serverbound, _) => {
            error!("Received unexpected serverbound login packet: {:?}", packet);
            Err(Error::InvalidPacket {
                id: packet.id(),
            })
        }
    }
}

async fn configuration_passthrough(
    _proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    _player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    match (direction, packet.id()) {
        (Direction::Clientbound, 0x00..=0x12) => {
            conn_context.client.write_packet(packet).await?;
            Ok(Status::Continue)
        }
        (Direction::Clientbound, _) => {
            error!(
                "Received unexpected clientbound configuration packet: {:?}",
                packet
            );
            Err(Error::InvalidPacket {
                id: packet.id(),
            })
        }
        (Direction::Serverbound, 0x00..=0x08) => {
            conn_context.server.write_packet(packet).await?;
            Ok(Status::Continue)
        }
        (Direction::Serverbound, _) => {
            error!(
                "Received unexpected serverbound configuration packet: {:?}",
                packet
            );
            Err(Error::InvalidPacket {
                id: packet.id(),
            })
        }
    }
}

async fn play_passthrough(
    _proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    _player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    match (direction, packet.id()) {
        (Direction::Clientbound, 0x00..=0x85) => {
            conn_context.client.write_packet(packet).await?;
            Ok(Status::Continue)
        }
        (Direction::Clientbound, _) => {
            error!("Received unexpected clientbound play packet: {:?}", packet);
            Err(Error::InvalidPacket {
                id: packet.id(),
            })
        }
        (Direction::Serverbound, 0x00..=0x41) => {
            conn_context.server.write_packet(packet).await?;
            Ok(Status::Continue)
        }
        (Direction::Serverbound, _) => {
            error!("Received unexpected serverbound play packet: {:?}", packet);
            Err(Error::InvalidPacket {
                id: packet.id(),
            })
        }
    }
}
