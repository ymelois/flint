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
    #[serde(deserialize_with = "deserialize_intent")]
    pub intent: Intent,
}

#[derive(Debug)]
enum Intent {
    Status,
    Login,
    Transfer,
}

fn deserialize_intent<'de, D>(deserializer: D) -> Result<Intent, D::Error>
where
    D: serde::de::Deserializer<'de>,
{
    let raw_intent: i32 = deserialize_varint(deserializer)?;
    match raw_intent {
        1 => Ok(Intent::Status),
        2 => Ok(Intent::Login),
        3 => Ok(Intent::Transfer),
        _ => Err(serde::de::Error::custom(format!(
            "Invalid intent: {raw_intent}"
        ))),
    }
}

impl Handshake {
    const ID: i32 = 0x00;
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
        Handshake::ID => {
            trace!("Serverbound: {packet:?}");

            let handshake: Handshake = from_slice(packet.data())?;
            debug!("{handshake:?}");

            // handshake.server_address =
            // String::from(state.server_host().as_ref());
            // handshake.server_port = state.server_port();

            context.server_write.write_packet(packet)?;

            match handshake.intent {
                Intent::Status => {
                    *context.stage = ConnectionStage::Status;
                }
                Intent::Login => {
                    *context.stage = ConnectionStage::Login;
                }
                Intent::Transfer => {
                    // after a transfer command from the Configuration or Play state, we
                    // should recieve a handshake with
                    // the Transfer intent, and then a login packet
                    *context.stage = ConnectionStage::Login;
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
