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
pub struct UpdateEnabledFeatures {
    pub feature_flags: Vec<String>,
}

impl Decode for UpdateEnabledFeatures {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self> {
        Ok(Self {
            feature_flags: decoder.decode_vec()?,
        })
    }
}

impl Encode for UpdateEnabledFeatures {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) {
        encoder.encode_array(&self.feature_flags);
    }
}
