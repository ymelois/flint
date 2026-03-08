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
pub struct PingRequest {
    timestamp: i64,
}

impl Decode for PingRequest {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(PingRequest {
            timestamp: decoder.decode_i64()?,
        })
    }
}

impl Encode for PingRequest {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_i64(self.timestamp)?;
        Ok(())
    }
}
