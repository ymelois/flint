use std::io;

use log::{
    debug,
    trace,
};
use protocol::de::{
    deserialize_varint,
    from_slice,
};
use serde::Deserialize;

use crate::context::{
    ConnectionContext,
    ConnectionStage,
};
use crate::error::{
    Error,
    Result,
};
use crate::packet::Packet;

#[derive(Debug, Deserialize)]
struct Handshake {
    #[serde(deserialize_with = "deserialize_varint")]
    pub protocol_version: i32,
    pub server_address: String,
    pub server_port: u16,
    #[serde(deserialize_with = "deserialize_varint")]
    pub intent: i32,
}

pub fn handle_serverbound_packet<'packet_ref, CW, SW, P>(
    context: &mut ConnectionContext<CW, SW>,
    packet: P,
) -> Result<()>
where
    CW: io::Write,
    SW: io::Write,
    P: AsRef<Packet<'packet_ref>>,
{
    let packet = packet.as_ref();

    match packet.id() {
        // 0x00 intention
        0x00 => {
            trace!("Serverbound (0x00 intention): {packet:?}");

            let handshake: Handshake = from_slice(packet.data())?;
            debug!("{handshake:?}");

            // handshake.server_address =
            // String::from(state.server_host().as_ref());
            // handshake.server_port = state.server_port();

            context.server_write.write_packet(packet)?;

            match handshake.intent {
                0x01 => {
                    *context.stage = ConnectionStage::Status;
                }
                0x02 => {
                    *context.stage = ConnectionStage::Login;
                }
                0x03 => {
                    // after a transfer command from the Configuration or Play state, we
                    // should recieve a handshake with
                    // the Transfer intent, and then a login packet
                    *context.stage = ConnectionStage::Login;
                }
                value => {
                    return Err(Error::InvalidIntent {
                        value,
                    });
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
