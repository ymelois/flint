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
pub struct CookieRequest {
    pub key: String,
}

impl Decode for CookieRequest {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            key: decoder.decode_string()?,
        })
    }
}

impl Encode for CookieRequest {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_str(&self.key)?;
        Ok(())
    }
}
