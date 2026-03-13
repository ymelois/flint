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
pub struct ClearDialog;

impl Decode for ClearDialog {
    fn decode<D: Decoder>(_decoder: &mut D) -> Result<Self, Error> { Ok(Self) }
}

impl Encode for ClearDialog {
    fn encode<E: Encoder>(
        &self,
        _encoder: &mut E,
    ) -> Result<(), Error> {
        Ok(())
    }
}
