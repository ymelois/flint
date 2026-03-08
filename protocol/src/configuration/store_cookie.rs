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
pub struct StoreCookie {
    pub key: String,
    pub payload: Vec<u8>,
}

impl Decode for StoreCookie {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            key: decoder.decode_string()?,
            payload: decoder.decode_bytes()?,
        })
    }
}

impl Encode for StoreCookie {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_str(&self.key)?;
        encoder.encode_bytes(&self.payload)?;
        Ok(())
    }
}
