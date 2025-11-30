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
            feature_flags: decoder.decode_vec_with(D::decode_string)?,
        })
    }
}

impl Encode for UpdateEnabledFeatures {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<()> {
        encoder.encode_slice_with(&self.feature_flags, |encoder, feature_flag| {
            encoder.encode_str(feature_flag)
        })?;
        Ok(())
    }
}
