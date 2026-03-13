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
pub struct ServerboundKeepAlive {
    pub id: i64,
}

impl Decode for ServerboundKeepAlive {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            id: decoder.decode_i64()?,
        })
    }
}

impl Encode for ServerboundKeepAlive {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_i64(self.id)?;
        Ok(())
    }
}
