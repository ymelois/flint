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
pub struct ServerboundFinishConfiguration;

impl Decode for ServerboundFinishConfiguration {
    fn decode<D: Decoder>(_decoder: &mut D) -> Result<Self> { Ok(Self) }
}

impl Encode for ServerboundFinishConfiguration {
    fn encode<E: Encoder>(
        &self,
        _encoder: &mut E,
    ) -> Result<()> {
        Ok(())
    }
}
