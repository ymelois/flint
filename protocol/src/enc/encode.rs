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
