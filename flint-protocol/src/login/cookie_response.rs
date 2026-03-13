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
        let key = decoder.decode_string()?;
        let has_payload = decoder.decode_bool()?;
        let payload = if has_payload {
            Some(decoder.decode_bytes()?)
        } else {
            None
        };

        Ok(Self {
            key,
            payload,
        })
    }
}

impl Encode for CookieResponse {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_str(&self.key)?;

        if let Some(payload) = &self.payload {
            encoder.encode_bool(true)?;
            encoder.encode_bytes(payload)?;
        } else {
            encoder.encode_bool(false)?;
        }

        Ok(())
    }
}
