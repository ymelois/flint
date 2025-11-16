mod byte_encoder;
mod encode;
mod encoder;

pub use byte_encoder::ByteEncoder;
pub use encode::Encode;
pub use encoder::Encoder;

pub fn to_bytes<T: Encode>(value: &T) -> Vec<u8> {
    let mut encoder = ByteEncoder::new();
    value.encode(&mut encoder);
    encoder.to_bytes()
}
