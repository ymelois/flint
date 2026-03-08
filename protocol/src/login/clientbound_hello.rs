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
pub struct ClientboundHello {
    pub server_id: String,
    pub public_key: Vec<u8>,
    pub verify_token: Vec<u8>,
    pub should_authenticate: bool,
}

impl Decode for ClientboundHello {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            server_id: decoder.decode_string()?,
            public_key: decoder.decode_bytes()?,
            verify_token: decoder.decode_bytes()?,
            should_authenticate: decoder.decode_bool()?,
        })
    }
}

impl Encode for ClientboundHello {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_str(&self.server_id)?;
        encoder.encode_bytes(&self.public_key)?;
        encoder.encode_bytes(&self.verify_token)?;
        encoder.encode_bool(self.should_authenticate)?;
        Ok(())
    }
}
