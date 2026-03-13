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
pub struct ChatSessionUpdate {
    pub session_id: Uuid,
    pub public_key: PublicKey,
}

impl Decode for ChatSessionUpdate {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            session_id: Uuid::decode(decoder)?,
            public_key: PublicKey::decode(decoder)?,
        })
    }
}

impl Encode for ChatSessionUpdate {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        self.session_id.encode(encoder)?;
        self.public_key.encode(encoder)?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct PublicKey {
    pub expires_at: i64,
    pub public_key: Vec<u8>,
    pub key_signature: Vec<u8>,
}

impl Decode for PublicKey {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            expires_at: decoder.decode_i64()?,
            public_key: decoder.decode_bytes()?,
            key_signature: decoder.decode_bytes()?,
        })
    }
}

impl Encode for PublicKey {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_i64(self.expires_at)?;
        encoder.encode_bytes(&self.public_key)?;
        encoder.encode_bytes(&self.key_signature)?;
        Ok(())
    }
}
