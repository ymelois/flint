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
pub struct ServerboundHello {
    pub name: String,
    pub uuid: Uuid,
}

impl Decode for ServerboundHello {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            name: decoder.decode_string()?,
            uuid: Uuid::decode(decoder)?,
        })
    }
}

impl Encode for ServerboundHello {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_str(&self.name)?;
        self.uuid.encode(encoder)?;
        Ok(())
    }
}
