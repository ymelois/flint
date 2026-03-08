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
pub struct UpdateTags {
    pub tags: Vec<Tags>,
}

impl Decode for UpdateTags {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            tags: decoder.decode_vec_with(Tags::decode)?,
        })
    }
}

impl Encode for UpdateTags {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_slice_with(&self.tags, |encoder, tag| tag.encode(encoder))?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct Tags {
    pub registry: String,
    pub tags: Vec<Tag>,
}

impl Decode for Tags {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            registry: decoder.decode_string()?,
            tags: decoder.decode_vec_with(Tag::decode)?,
        })
    }
}

impl Encode for Tags {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_str(&self.registry)?;
        encoder.encode_slice_with(&self.tags, |encoder, tag| tag.encode(encoder))?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct Tag {
    pub name: String,
    pub entries: Vec<i32>,
}

impl Decode for Tag {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            name: decoder.decode_string()?,
            entries: decoder.decode_vec_with(D::decode_varint)?,
        })
    }
}

impl Encode for Tag {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_str(&self.name)?;
        encoder.encode_slice_with(&self.entries, |encoder, value| {
            encoder.encode_varint(*value)
        })?;
        Ok(())
    }
}
