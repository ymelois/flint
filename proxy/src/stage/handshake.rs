use protocol::handshake::{
    Handshake,
    Intent,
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

impl_packet!(Handshake[ID = 0x00]);

pub async fn handle_serverbound_packet(
    proxy_context: &ProxyContext,
    conn_context: ConnectionContext<'_>,
    _player_context: &mut PlayerContext,
    packet: &Packet<'static>,
) -> Result<()> {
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
                .write_packet(handshake.to_packet())
                .await?;

            match handshake.intent {
                Intent::Status => {
                    *conn_context.stage = ConnectionStage::Status;
                }
                Intent::Login => {
                    *conn_context.stage = ConnectionStage::Login;
                }
                Intent::Transfer => {
                    // after a transfer command from the Configuration or Play state,
                    // we should receive a handshake with the Transfer intent,
                    // and then a login packet
                    *conn_context.stage = ConnectionStage::Login;
                }
            }
        }
        _ => {
            return Err(Error::InvalidPacket {
                id: packet.id(),
            });
        }
    }

    Ok(())
}
