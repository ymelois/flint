use packet_io::{
    Packet,
    PacketId as _,
};
use protocol::login::LoginCompression;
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
use crate::util::packet_ext::FromPacket as _;

pub async fn compression_handler(
    _proxy_state: &ProxyState,
    proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    match conn_context.stage {
        ConnectionStage::Handshake => Ok(Status::Pass),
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
        ConnectionStage::Configuration => Ok(Status::Pass),
        ConnectionStage::Play => Ok(Status::Pass),
    }
}

async fn handle_login(
    _proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    _player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    if direction == Direction::Serverbound {
        return Ok(Status::Pass);
    }

    match packet.id() {
        LoginCompression::ID => {
            let login_compression = LoginCompression::from_packet(packet)?;
            debug!("Received: {login_compression:?}");

            let threshold = login_compression.size.cast_unsigned() as usize;

            conn_context.client.write_packet(packet).await?;

            if threshold == 0 {
                conn_context.client.unset_compression();
                conn_context.server.unset_compression();
            } else {
                conn_context.client.set_compression(threshold);
                conn_context.server.set_compression(threshold);
            }

            Ok(Status::Continue)
        }
        _ => Ok(Status::Pass),
    }
}
