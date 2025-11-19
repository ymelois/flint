use protocol::configuration::{
    ClientInformation,
    ServerboundFinishConfiguration,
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
};

impl_packet!(ClientInformation[ID = 0x00]);

pub async fn handle_clientbound_packet(
    _proxy_context: &ProxyContext,
    conn_context: ConnectionContext<'_>,
    _player_context: &mut PlayerContext,
    packet: &Packet<'static>,
) -> Result<()> {
    match packet.id() {
        ClientInformation::ID => {
            let client_information = ClientInformation::from_packet(packet)?;
            debug!("Received: {client_information:?}");

            conn_context.client.write_packet(packet).await?;
        }
        ..=0x12 => {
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

impl_packet!(ServerboundFinishConfiguration[ID = 0x03]);

pub async fn handle_serverbound_packet(
    _proxy_context: &ProxyContext,
    conn_context: ConnectionContext<'_>,
    _player_context: &mut PlayerContext,
    packet: &Packet<'static>,
) -> Result<()> {
    match packet.id() {
        ServerboundFinishConfiguration::ID => {
            let serverbound_finish_configuration =
                ServerboundFinishConfiguration::from_packet(packet)?;
            debug!("Received: {serverbound_finish_configuration:?}");

            conn_context.server.write_packet(packet).await?;

            *conn_context.stage = ConnectionStage::Play;
        }
        ..=0x08 => {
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
