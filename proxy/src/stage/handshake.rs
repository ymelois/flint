use std::io;

use log::debug;
use protocol::handshake::{
    Handshake,
    Intent,
};

use crate::context::{
    ConnectionContext,
    ConnectionStage,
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

pub fn handle_serverbound_packet<'packet_ref, CW, SW, P>(
    proxy_context: &ProxyContext,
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
        Handshake::ID => {
            let mut handshake = Handshake::from_packet(packet)?;
            debug!("Received: {handshake:?}");

            handshake
                .server_address
                .clone_from(&proxy_context.server_host);
            handshake.server_port = proxy_context.server_port;
            debug!("Corrected: {handshake:?}");

            conn_context.server.write_packet(handshake.to_packet())?;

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
