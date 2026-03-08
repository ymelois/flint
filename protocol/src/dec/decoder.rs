use crate::error::Error;

pub trait Decoder {
    fn decode_bool(&mut self) -> Result<bool, Error>;
    fn decode_i8(&mut self) -> Result<i8, Error>;
    fn decode_i16(&mut self) -> Result<i16, Error>;
    fn decode_i32(&mut self) -> Result<i32, Error>;
    fn decode_i64(&mut self) -> Result<i64, Error>;
    fn decode_i128(&mut self) -> Result<i128, Error>;
    fn decode_u8(&mut self) -> Result<u8, Error>;
    fn decode_u16(&mut self) -> Result<u16, Error>;
    fn decode_u32(&mut self) -> Result<u32, Error>;
    fn decode_u64(&mut self) -> Result<u64, Error>;
    fn decode_u128(&mut self) -> Result<u128, Error>;
    fn decode_f32(&mut self) -> Result<f32, Error>;
    fn decode_f64(&mut self) -> Result<f64, Error>;
    fn decode_option_with<T, F>(
        &mut self,
        f: F,
    ) -> Result<Option<T>, Error>
    where
        F: FnMut(&mut Self) -> Result<T, Error>;
    fn decode_prefixed_option_with<T, F>(
        &mut self,
        f: F,
    ) -> Result<Option<T>, Error>
    where
        F: FnMut(&mut Self) -> Result<T, Error>;
    fn decode_bytes(&mut self) -> Result<Vec<u8>, Error>;
    fn decode_all_bytes(&mut self) -> Result<Vec<u8>, Error>;
    fn decode_vec_with<T, F>(
        &mut self,
        f: F,
    ) -> Result<Vec<T>, Error>
    where
        F: FnMut(&mut Self) -> Result<T, Error>;
    fn decode_string(&mut self) -> Result<String, Error>;
    fn decode_varint(&mut self) -> Result<i32, Error>;
    fn decode_varlong(&mut self) -> Result<i64, Error>;
}
