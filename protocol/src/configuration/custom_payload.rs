use crate::dec::{
    Decode,
    Decoder,
};
use crate::enc::{
    Encode,
    Encoder,
};
use crate::error::Result;

#[derive(Debug)]
pub struct CustomPayload {
    pub channel: String,
    pub data: Vec<u8>,
}

impl Decode for CustomPayload {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self> {
        Ok(Self {
            channel: decoder.decode_string()?,
            data: decoder.decode_all_bytes()?,
        })
    }
}

impl Encode for CustomPayload {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) {
        encoder.encode_str(&self.channel);
        encoder.encode_all_bytes(&self.data);
    }
}
