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
pub struct ShowDialog {
    dialog: Vec<u8>, // TODO: handle NBT
}

impl Decode for ShowDialog {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            dialog: decoder.decode_bytes()?,
        })
    }
}

impl Encode for ShowDialog {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_bytes(&self.dialog)?;
        Ok(())
    }
}
