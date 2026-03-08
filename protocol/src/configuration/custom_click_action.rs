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
pub struct CustomClickAction {
    pub id: String,
    pub payload: Vec<u8>, // TODO: handle NBT
}

impl Decode for CustomClickAction {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            id: decoder.decode_string()?,
            payload: decoder.decode_bytes()?,
        })
    }
}

impl Encode for CustomClickAction {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_str(&self.id)?;
        encoder.encode_bytes(&self.payload)?;
        Ok(())
    }
}
