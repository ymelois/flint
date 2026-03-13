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
use crate::types::TextComponent;

#[derive(Debug)]
pub struct ResourcePackPush {
    pub uuid: Uuid,
    pub url: String,
    pub hash: String,
    pub forced: bool,
    pub prompt_message: Option<TextComponent>,
}

impl Decode for ResourcePackPush {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            uuid: Uuid::decode(decoder)?,
            url: decoder.decode_string()?,
            hash: decoder.decode_string()?,
            forced: decoder.decode_bool()?,
            prompt_message: decoder.decode_prefixed_option_with(TextComponent::decode)?,
        })
    }
}

impl Encode for ResourcePackPush {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        self.uuid.encode(encoder)?;
        encoder.encode_str(&self.url)?;
        encoder.encode_str(&self.hash)?;
        encoder.encode_bool(self.forced)?;
        encoder.encode_prefixed_option_with(&self.prompt_message, |encoder, prompt_message| {
            prompt_message.encode(encoder)
        })?;
        Ok(())
    }
}
