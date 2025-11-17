use std::io;

use log::debug;
use protocol::status::status_response::Description;
use protocol::status::{
    PingRequest,
    PongResponse,
    StatusRequest,
    StatusResponse,
};

use crate::context::{
    ConnectionContext,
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

pub fn handle_clientbound_packet<'packet_ref, CW, SW, P>(
    _proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext<CW, SW>,
    packet: P,
) -> Result<()>
where
    CW: io::Write,
    SW: io::Write,
    P: AsRef<Packet<'packet_ref>>,
{
    let packet = packet.as_ref();

    match packet.id() {
        StatusResponse::ID => {
            let mut status_response = StatusResponse::from_packet(packet)?;
            debug!("Received: {status_response:?}");

            match &mut status_response.response.description {
                None => {
                    status_response.response.description = Some(Description {
                        text: "proxied by minecraft-rs 🦀".to_owned(),
                        color: Some("#d34516".to_owned()),
                        extra: None,
                    });
                }
                Some(description) => match &mut description.extra {
                    None => {
                        description.extra = Some(vec![Description {
                            text: "\nproxied by minecraft-rs 🦀".to_owned(),
                            color: Some("#d34516".to_owned()),
                            extra: None,
                        }]);
                    }
                    Some(extra) => extra.push(Description {
                        text: "\nproxied by minecraft-rs 🦀".to_owned(),
                        color: Some("#d34516".to_owned()),
                        extra: None,
                    }),
                },
            }

            debug!("Sending: {status_response:?}");

            conn_context
                .client
                .write_packet(status_response.to_packet())?;
        }
        PongResponse::ID => {
            let pong_response = PongResponse::from_packet(packet)?;
            debug!("Received: {pong_response:?}");

            conn_context.client.write_packet(packet)?;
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

pub fn handle_serverbound_packet<'packet_ref, CW, SW, P>(
    _proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext<CW, SW>,
    packet: P,
) -> Result<()>
where
    CW: io::Write,
    SW: io::Write,
    P: AsRef<Packet<'packet_ref>>,
{
    let packet = packet.as_ref();

    match packet.id() {
        StatusRequest::ID => {
            let status_request = StatusRequest::from_packet(packet)?;
            debug!("Received: {status_request:?}");

            conn_context.server.write_packet(packet)?;
        }
        PingRequest::ID => {
            let ping_request = PingRequest::from_packet(packet)?;
            debug!("Received: {ping_request:?}");

            conn_context.server.write_packet(packet)?;
        }
        _ => {
            return Err(Error::InvalidPacket {
                id: packet.id(),
            });
        }
    }

    Ok(())
}
