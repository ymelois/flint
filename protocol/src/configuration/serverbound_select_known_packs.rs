pub use super::clientbound_select_known_packs::Pack;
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
pub struct ServerboundSelectKnownPacks {
    pub known_packs: Vec<Pack>,
}

impl Decode for ServerboundSelectKnownPacks {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            known_packs: decoder.decode_vec_with(Pack::decode)?,
        })
    }
}

impl Encode for ServerboundSelectKnownPacks {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_slice_with(&self.known_packs, |encoder, pack| pack.encode(encoder))?;
        Ok(())
    }
}
