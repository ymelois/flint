use serde::Deserialize;
use uuid::Uuid;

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
pub struct LoginFinished {
    pub uuid: Uuid,
    pub username: String,
    pub properties: Vec<Property>,
}

impl Decode for LoginFinished {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            uuid: Uuid::decode(decoder)?,
            username: decoder.decode_string()?,
            properties: decoder.decode_vec_with(Property::decode)?,
        })
    }
}

impl Encode for LoginFinished {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        self.uuid.encode(encoder)?;
        encoder.encode_str(&self.username)?;
        encoder.encode_slice_with(&self.properties, |encoder, property| {
            property.encode(encoder)
        })?;
        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Property {
    pub name: String,
    pub value: String,
    pub signature: Option<String>,
}

impl Decode for Property {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            name: decoder.decode_string()?,
            value: decoder.decode_string()?,
            signature: decoder.decode_prefixed_option_with(D::decode_string)?,
        })
    }
}

impl Encode for Property {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_str(&self.name)?;
        encoder.encode_str(&self.value)?;
        encoder.encode_prefixed_option_with(&self.signature, |encoder, signature| {
            encoder.encode_str(signature)
        })?;
        Ok(())
    }
}
