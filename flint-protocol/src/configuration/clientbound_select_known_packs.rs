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
pub struct ClientboundSelectKnownPacks {
    pub known_packs: Vec<Pack>,
}

impl Decode for ClientboundSelectKnownPacks {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            known_packs: decoder.decode_vec_with(Pack::decode)?,
        })
    }
}

impl Encode for ClientboundSelectKnownPacks {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_slice_with(&self.known_packs, |encoder, pack| pack.encode(encoder))?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct Pack {
    pub namespace: String,
    pub id: String,
    pub version: String,
}

impl Decode for Pack {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            namespace: decoder.decode_string()?,
            id: decoder.decode_string()?,
            version: decoder.decode_string()?,
        })
    }
}

impl Encode for Pack {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_str(&self.namespace)?;
        encoder.encode_str(&self.id)?;
        encoder.encode_str(&self.version)?;
        Ok(())
    }
}
