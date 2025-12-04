use packet_io::Packet;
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

pub async fn legacy_handler(
    _proxy_state: &ProxyState,
    _proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    _player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    if conn_context.stage != ConnectionStage::Handshake {
        return Ok(Status::Pass);
    }

    if !packet.is_legacy() {
        conn_context.client.maybe_legacy(false);
        conn_context.server.maybe_legacy(false);
        return Ok(Status::Pass);
    }

    match direction {
        Direction::Clientbound => {
            debug!("Sending legacy packet to client");
            conn_context.client.write_packet(packet).await?;
        }
        Direction::Serverbound => {
            debug!("Sending legacy packet to server");
            conn_context.server.write_packet(packet).await?;
        }
    }

    Ok(Status::Continue)
}
