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
pub struct SelectKnownPacks {
    pub known_packs: Vec<Pack>,
}

impl Decode for SelectKnownPacks {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self> {
        Ok(Self {
            known_packs: decoder.decode_vec()?,
        })
    }
}

impl Encode for SelectKnownPacks {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) {
        encoder.encode_array(&self.known_packs);
    }
}

#[derive(Debug)]
pub struct Pack {
    pub namespace: String,
    pub id: String,
    pub version: String,
}

impl Decode for Pack {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self> {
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
    ) {
        encoder.encode_str(&self.namespace);
        encoder.encode_str(&self.id);
        encoder.encode_str(&self.version);
    }
}
