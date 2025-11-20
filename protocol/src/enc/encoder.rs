pub trait Encoder {
    fn encode_bool(
        &mut self,
        value: bool,
    );
    fn encode_i8(
        &mut self,
        value: i8,
    );
    fn encode_i16(
        &mut self,
        value: i16,
    );
    fn encode_i32(
        &mut self,
        value: i32,
    );
    fn encode_i64(
        &mut self,
        value: i64,
    );
    fn encode_i128(
        &mut self,
        value: i128,
    );
    fn encode_u8(
        &mut self,
        value: u8,
    );
    fn encode_u16(
        &mut self,
        value: u16,
    );
    fn encode_u32(
        &mut self,
        value: u32,
    );
    fn encode_u64(
        &mut self,
        value: u64,
    );
    fn encode_u128(
        &mut self,
        value: u128,
    );
    fn encode_f32(
        &mut self,
        value: f32,
    );
    fn encode_f64(
        &mut self,
        value: f64,
    );
    fn encode_option_with<T, F>(
        &mut self,
        value: &Option<T>,
        f: F,
    ) where
        Self: Sized,
        F: FnMut(&mut Self, &T);
    fn encode_prefixed_option_with<T, F>(
        &mut self,
        value: &Option<T>,
        f: F,
    ) where
        Self: Sized,
        F: FnMut(&mut Self, &T);
    fn encode_bytes(
        &mut self,
        value: &[u8],
    );
    fn encode_all_bytes(
        &mut self,
        value: &[u8],
    );
    fn encode_array_with<T, F>(
        &mut self,
        value: &[T],
        f: F,
    ) where
        F: FnMut(&mut Self, &T);
    fn encode_str(
        &mut self,
        value: &str,
    );
    fn encode_varint(
        &mut self,
        value: i32,
    );
    fn encode_varlong(
        &mut self,
        value: i64,
    );
}
