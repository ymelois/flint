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
pub struct CustomReportDetails {
    pub details: Vec<Detail>,
}

impl Decode for CustomReportDetails {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            details: decoder.decode_vec_with(Detail::decode)?,
        })
    }
}

impl Encode for CustomReportDetails {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_slice_with(&self.details, |encoder, detail| detail.encode(encoder))?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct Detail {
    pub title: String,
    pub description: String,
}

impl Decode for Detail {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            title: decoder.decode_string()?,
            description: decoder.decode_string()?,
        })
    }
}

impl Encode for Detail {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_str(&self.title)?;
        encoder.encode_str(&self.description)?;
        Ok(())
    }
}
