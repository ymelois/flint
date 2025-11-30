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
pub struct PongResponse {
    timestamp: i64,
}

impl Decode for PongResponse {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self> {
        Ok(Self {
            timestamp: decoder.decode_i64()?,
        })
    }
}

impl Encode for PongResponse {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<()> {
        encoder.encode_i64(self.timestamp)?;
        Ok(())
    }
}
