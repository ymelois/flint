use std::io;

use log::debug;
use protocol::dec::{
    Decode,
    Decoder,
    from_bytes,
};
use protocol::enc::{
    Encode,
    Encoder,
};
use protocol::error::Error as ProtocolError;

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
    Packet,
    ToPacket,
};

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
            let mut handshake: Handshake = from_bytes(packet.data())?;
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

#[derive(Debug)]
struct Handshake {
    pub protocol_version: i32,
    pub server_address: String,
    pub server_port: u16,
    pub intent: Intent,
}

#[derive(Debug)]
enum Intent {
    Status,
    Login,
    Transfer,
}

impl ToPacket for Handshake {
    const ID: i32 = 0x00;
}

impl Decode for Handshake {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, ProtocolError> {
        Ok(Self {
            protocol_version: decoder.decode_varint()?,
            server_address: decoder.decode_string()?,
            server_port: decoder.decode_u16()?,
            intent: Intent::decode(decoder)?,
        })
    }
}

impl Encode for Handshake {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) {
        encoder.encode_varint(self.protocol_version);
        encoder.encode_str(&self.server_address);
        encoder.encode_u16(self.server_port);
        self.intent.encode(encoder);
    }
}

impl Decode for Intent {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, ProtocolError> {
        let raw_intent = decoder.decode_varint()?;

        match raw_intent {
            1 => Ok(Intent::Status),
            2 => Ok(Intent::Login),
            3 => Ok(Intent::Transfer),
            _ => Err(ProtocolError::custom(format!(
                "Invalid intent: {raw_intent}"
            ))),
        }
    }
}

impl Encode for Intent {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) {
        encoder.encode_varint(match self {
            Intent::Status => 1,
            Intent::Login => 2,
            Intent::Transfer => 3,
        });
    }
}
