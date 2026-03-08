use crate::error::Error;

pub trait Encoder {
    fn encode_bool(
        &mut self,
        value: bool,
    ) -> Result<(), Error>;
    fn encode_i8(
        &mut self,
        value: i8,
    ) -> Result<(), Error>;
    fn encode_i16(
        &mut self,
        value: i16,
    ) -> Result<(), Error>;
    fn encode_i32(
        &mut self,
        value: i32,
    ) -> Result<(), Error>;
    fn encode_i64(
        &mut self,
        value: i64,
    ) -> Result<(), Error>;
    fn encode_i128(
        &mut self,
        value: i128,
    ) -> Result<(), Error>;
    fn encode_u8(
        &mut self,
        value: u8,
    ) -> Result<(), Error>;
    fn encode_u16(
        &mut self,
        value: u16,
    ) -> Result<(), Error>;
    fn encode_u32(
        &mut self,
        value: u32,
    ) -> Result<(), Error>;
    fn encode_u64(
        &mut self,
        value: u64,
    ) -> Result<(), Error>;
    fn encode_u128(
        &mut self,
        value: u128,
    ) -> Result<(), Error>;
    fn encode_f32(
        &mut self,
        value: f32,
    ) -> Result<(), Error>;
    fn encode_f64(
        &mut self,
        value: f64,
    ) -> Result<(), Error>;
    fn encode_option_with<T, F>(
        &mut self,
        value: &Option<T>,
        f: F,
    ) -> Result<(), Error>
    where
        Self: Sized,
        F: FnMut(&mut Self, &T) -> Result<(), Error>;
    fn encode_prefixed_option_with<T, F>(
        &mut self,
        value: &Option<T>,
        f: F,
    ) -> Result<(), Error>
    where
        Self: Sized,
        F: FnMut(&mut Self, &T) -> Result<(), Error>;
    fn encode_bytes(
        &mut self,
        value: &[u8],
    ) -> Result<(), Error>;
    fn encode_all_bytes(
        &mut self,
        value: &[u8],
    ) -> Result<(), Error>;
    fn encode_slice_with<T, F>(
        &mut self,
        value: &[T],
        f: F,
    ) -> Result<(), Error>
    where
        F: FnMut(&mut Self, &T) -> Result<(), Error>;
    fn encode_str(
        &mut self,
        value: &str,
    ) -> Result<(), Error>;
    fn encode_varint(
        &mut self,
        value: i32,
    ) -> Result<(), Error>;
    fn encode_varlong(
        &mut self,
        value: i64,
    ) -> Result<(), Error>;
}
