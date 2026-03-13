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
pub struct LoginCompression {
    pub size: i32,
}

impl Decode for LoginCompression {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            size: decoder.decode_varint()?,
        })
    }
}

impl Encode for LoginCompression {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_varint(self.size)?;
        Ok(())
    }
}
