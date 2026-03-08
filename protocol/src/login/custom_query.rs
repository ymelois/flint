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
pub struct CustomQuery {
    pub message_id: i32,
    pub channel: String,
    pub data: Vec<u8>,
}

impl Decode for CustomQuery {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            message_id: decoder.decode_varint()?,
            channel: decoder.decode_string()?,
            data: decoder.decode_all_bytes()?,
        })
    }
}

impl Encode for CustomQuery {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_varint(self.message_id)?;
        encoder.encode_str(&self.channel)?;
        encoder.encode_all_bytes(&self.data)?;
        Ok(())
    }
}
