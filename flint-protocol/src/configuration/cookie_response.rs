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
pub struct CookieResponse {
    pub key: String,
    pub payload: Option<Vec<u8>>,
}

impl Decode for CookieResponse {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            key: decoder.decode_string()?,
            payload: decoder.decode_prefixed_option_with(D::decode_bytes)?,
        })
    }
}

impl Encode for CookieResponse {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_str(&self.key)?;
        encoder.encode_prefixed_option_with(&self.payload, |encoder, payload| {
            encoder.encode_bytes(payload)
        })?;
        Ok(())
    }
}
