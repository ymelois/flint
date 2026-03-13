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
pub struct Pong {
    pub id: i32,
}

impl Decode for Pong {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            id: decoder.decode_i32()?,
        })
    }
}

impl Encode for Pong {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_i32(self.id)?;
        Ok(())
    }
}
