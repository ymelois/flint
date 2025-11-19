use protocol::status::{
    PingRequest,
    PongResponse,
    StatusRequest,
    StatusResponse,
};
use protocol::types::TextComponent;
use tracing::debug;

use crate::context::{
    ConnectionContext,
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

impl_packet!(StatusResponse[ID = 0x00]);
impl_packet!(PongResponse[ID = 0x01]);

pub async fn handle_clientbound_packet(
    _proxy_context: &ProxyContext,
    conn_context: ConnectionContext<'_>,
    _player_context: &mut PlayerContext,
    packet: &Packet<'static>,
) -> Result<()> {
    match packet.id() {
        StatusResponse::ID => {
            let mut status_response = StatusResponse::from_packet(packet)?;
            debug!("Received: {status_response:?}");

            match &mut status_response.response.description {
                None => {
                    status_response.response.description = Some(TextComponent {
                        text: "proxied by minecraft-rs 🦀".to_owned(),
                        color: Some("#d34516".to_owned()),
                        extra: None,
                    });
                }
                Some(description) => match &mut description.extra {
                    None => {
                        description.extra = Some(vec![TextComponent {
                            text: "\nproxied by minecraft-rs 🦀".to_owned(),
                            color: Some("#d34516".to_owned()),
                            extra: None,
                        }]);
                    }
                    Some(extra) => extra.push(TextComponent {
                        text: "\nproxied by minecraft-rs 🦀".to_owned(),
                        color: Some("#d34516".to_owned()),
                        extra: None,
                    }),
                },
            }

            debug!("Sending: {status_response:?}");

            conn_context
                .client
                .write_packet(status_response.to_packet())
                .await?;
        }
        PongResponse::ID => {
            let pong_response = PongResponse::from_packet(packet)?;
            debug!("Received: {pong_response:?}");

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

impl_packet!(StatusRequest[ID = 0x00]);
impl_packet!(PingRequest[ID = 0x01]);

pub async fn handle_serverbound_packet(
    _proxy_context: &ProxyContext,
    conn_context: ConnectionContext<'_>,
    _player_context: &mut PlayerContext,
    packet: &Packet<'static>,
) -> Result<()> {
    match packet.id() {
        StatusRequest::ID => {
            let status_request = StatusRequest::from_packet(packet)?;
            debug!("Received: {status_request:?}");

            conn_context.server.write_packet(packet).await?;
        }
        PingRequest::ID => {
            let ping_request = PingRequest::from_packet(packet)?;
            debug!("Received: {ping_request:?}");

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
