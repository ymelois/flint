use uuid::Uuid;

use super::Encoder;
use crate::error::Error;

pub trait Encode {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error>;
}

impl<T: Encode> Encode for &T {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        (*self).encode(encoder)
    }
}

impl Encode for Uuid {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_u128(self.as_u128())
    }
}
