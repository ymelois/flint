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
pub struct CustomQueryAnswer {
    pub message_id: i32,
    pub data: Option<Vec<u8>>,
}

impl Decode for CustomQueryAnswer {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        let message_id = decoder.decode_varint()?;
        let has_data = decoder.decode_bool()?;
        let data = if has_data {
            Some(decoder.decode_bytes()?)
        } else {
            None
        };

        Ok(Self {
            message_id,
            data,
        })
    }
}

impl Encode for CustomQueryAnswer {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_varint(self.message_id)?;

        if let Some(data) = &self.data {
            encoder.encode_bool(true)?;
            encoder.encode_bytes(data)?;
        } else {
            encoder.encode_bool(false)?;
        }

        Ok(())
    }
}
