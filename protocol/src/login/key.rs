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
pub struct Key {
    pub shared_secret: Vec<u8>,
    pub verify_token: Vec<u8>,
}

impl Decode for Key {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self> {
        Ok(Self {
            shared_secret: decoder.decode_bytes()?,
            verify_token: decoder.decode_bytes()?,
        })
    }
}

impl Encode for Key {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<()> {
        encoder.encode_bytes(&self.shared_secret)?;
        encoder.encode_bytes(&self.verify_token)?;
        Ok(())
    }
}
