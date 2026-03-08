mod byte_encoder;
mod encode;
mod encoder;

pub use byte_encoder::ByteEncoder;
pub use encode::Encode;
pub use encoder::Encoder;

use crate::error::Error;

pub fn to_bytes<T: Encode>(value: &T) -> Result<Vec<u8>, Error> {
    let mut encoder = ByteEncoder::new();
    value.encode(&mut encoder)?;
    Ok(encoder.to_bytes())
}
