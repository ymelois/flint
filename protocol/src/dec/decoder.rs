use crate::error::Result;

pub trait Decoder {
    fn decode_bool(&mut self) -> Result<bool>;
    fn decode_i8(&mut self) -> Result<i8>;
    fn decode_i16(&mut self) -> Result<i16>;
    fn decode_i32(&mut self) -> Result<i32>;
    fn decode_i64(&mut self) -> Result<i64>;
    fn decode_i128(&mut self) -> Result<i128>;
    fn decode_u8(&mut self) -> Result<u8>;
    fn decode_u16(&mut self) -> Result<u16>;
    fn decode_u32(&mut self) -> Result<u32>;
    fn decode_u64(&mut self) -> Result<u64>;
    fn decode_u128(&mut self) -> Result<u128>;
    fn decode_f32(&mut self) -> Result<f32>;
    fn decode_f64(&mut self) -> Result<f64>;
    fn decode_option_with<T, F>(
        &mut self,
        f: F,
    ) -> Result<Option<T>>
    where
        F: FnMut(&mut Self) -> Result<T>;
    fn decode_prefixed_option_with<T, F>(
        &mut self,
        f: F,
    ) -> Result<Option<T>>
    where
        F: FnMut(&mut Self) -> Result<T>;
    fn decode_bytes(&mut self) -> Result<Vec<u8>>;
    fn decode_all_bytes(&mut self) -> Result<Vec<u8>>;
    fn decode_vec_with<T, F>(
        &mut self,
        f: F,
    ) -> Result<Vec<T>>
    where
        F: FnMut(&mut Self) -> Result<T>;
    fn decode_string(&mut self) -> Result<String>;
    fn decode_varint(&mut self) -> Result<i32>;
    fn decode_varlong(&mut self) -> Result<i64>;
}
