use uuid::Uuid;

use super::Encoder;
use crate::error::Result;

pub trait Encode {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<()>;
}

impl<T: Encode> Encode for &T {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<()> {
        (*self).encode(encoder)
    }
}

impl Encode for Uuid {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<()> {
        encoder.encode_u128(self.as_u128())
    }
}
