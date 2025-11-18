use uuid::Uuid;

use super::Decoder;
use crate::error::Result;

pub trait Decode: Sized {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self>;
}

impl Decode for String {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self> { decoder.decode_string() }
}

impl Decode for Uuid {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self> {
        Ok(Uuid::from_u128(decoder.decode_u128()?))
    }
}
