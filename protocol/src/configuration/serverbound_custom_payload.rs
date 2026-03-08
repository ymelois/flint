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
pub struct ServerboundCustomPayload {
    pub channel: String,
    pub data: Vec<u8>,
}

impl Decode for ServerboundCustomPayload {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            channel: decoder.decode_string()?,
            data: decoder.decode_all_bytes()?,
        })
    }
}

impl Encode for ServerboundCustomPayload {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_str(&self.channel)?;
        encoder.encode_all_bytes(&self.data)?;
        Ok(())
    }
}
