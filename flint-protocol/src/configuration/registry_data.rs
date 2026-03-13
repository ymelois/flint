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
pub struct RegistryData {
    pub registry_id: String,
    pub entries: Vec<Entry>,
}

impl Decode for RegistryData {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            registry_id: decoder.decode_string()?,
            entries: decoder.decode_vec_with(Entry::decode)?,
        })
    }
}

impl Encode for RegistryData {
    fn encode<E: Encoder>(
        &self,
        _encoder: &mut E,
    ) -> Result<(), Error> {
        Ok(())
    }
}

#[derive(Debug)]
pub struct Entry {
    pub id: String,
    pub data: Vec<u8>, // TODO: parse NBT
}

impl Decode for Entry {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            id: decoder.decode_string()?,
            data: decoder.decode_bytes()?,
        })
    }
}

impl Encode for Entry {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_str(&self.id)?;
        encoder.encode_bytes(&self.data)?;
        Ok(())
    }
}
