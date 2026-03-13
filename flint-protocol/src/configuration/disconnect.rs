use crate::dec::{
    Decode,
    Decoder,
};
use crate::enc::{
    Encode,
    Encoder,
};
use crate::error::Error;
use crate::types::TextComponent;

#[derive(Debug)]
pub struct Disconnect {
    pub reason: TextComponent,
}

impl Decode for Disconnect {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            reason: TextComponent::decode(decoder)?,
        })
    }
}

impl Encode for Disconnect {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        self.reason.encode(encoder)?;
        Ok(())
    }
}
