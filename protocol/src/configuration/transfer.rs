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
pub struct Transfer {
    pub host: String,
    pub port: i32,
}

impl Decode for Transfer {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            host: decoder.decode_string()?,
            port: decoder.decode_varint()?,
        })
    }
}

impl Encode for Transfer {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_str(&self.host)?;
        encoder.encode_varint(self.port)?;
        Ok(())
    }
}
