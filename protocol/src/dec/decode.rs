use super::Decoder;
use crate::error::Result;

pub trait Decode: Sized {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self>;
}
