use crate::dec::{
    Decode,
    Decoder,
};
use crate::enc::{
    Encode,
    Encoder,
};
use crate::error::Error;

#[derive(Debug)]
pub struct Handshake {
    pub protocol_version: i32,
    pub server_address: String,
    pub server_port: u16,
    pub intent: Intent,
}

packet_io::impl_packet_id!(Handshake, 0x00);

impl Decode for Handshake {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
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
    ) -> Result<(), Error> {
        encoder.encode_varint(self.protocol_version)?;
        encoder.encode_str(&self.server_address)?;
        encoder.encode_u16(self.server_port)?;
        self.intent.encode(encoder)?;
        Ok(())
    }
}

#[derive(Debug)]
pub enum Intent {
    Status,
    Login,
    Transfer,
}

impl Decode for Intent {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        let raw_intent = decoder.decode_varint()?;

        match raw_intent {
            1 => Ok(Intent::Status),
            2 => Ok(Intent::Login),
            3 => Ok(Intent::Transfer),
            _ => Err(Error::custom(format!("Invalid intent: {raw_intent}"))),
        }
    }
}

impl Encode for Intent {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_varint(match self {
            Intent::Status => 1,
            Intent::Login => 2,
            Intent::Transfer => 3,
        })?;
        Ok(())
    }
}
