use uuid::Uuid;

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
pub struct ResourcePackPop {
    pub uuid: Uuid,
}

impl Decode for ResourcePackPop {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self> {
        Ok(Self {
            uuid: Uuid::decode(decoder)?,
        })
    }
}

impl Encode for ResourcePackPop {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<()> {
        self.uuid.encode(encoder)?;
        Ok(())
    }
}
