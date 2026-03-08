mod byte_decoder;
mod decode;
mod decoder;

pub use byte_decoder::ByteDecoder;
pub use decode::Decode;
pub use decoder::Decoder;

use crate::error::Error;

pub fn from_bytes<T: Decode>(data: &[u8]) -> Result<T, Error> {
    let mut decoder = ByteDecoder::from_slice(data);
    T::decode(&mut decoder)
}
