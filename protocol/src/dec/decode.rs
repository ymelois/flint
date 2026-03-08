use uuid::Uuid;

use super::Decoder;
use crate::error::Error;

pub trait Decode: Sized {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error>;
}

impl Decode for Uuid {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Uuid::from_u128(decoder.decode_u128()?))
    }
}
