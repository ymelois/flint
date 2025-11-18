use uuid::Uuid;

use super::Encoder;

pub trait Encode {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    );
}

impl<T: Encode> Encode for &T {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) {
        (*self).encode(encoder);
    }
}

impl Encode for String {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) {
        encoder.encode_str(self);
    }
}

impl Encode for Uuid {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) {
        encoder.encode_u128(self.as_u128());
    }
}
