use super::{
    Encode,
    Encoder,
};

const SEGMENT_MASK: u8 = 0b0111_1111;
const CONTINUE_MASK: u8 = 0b1000_0000;

#[derive(Debug, Default)]
pub struct ByteEncoder {
    buffer: Vec<u8>,
}

impl ByteEncoder {
    #[must_use]
    pub fn new() -> Self { Self::default() }

    #[must_use]
    pub fn to_bytes(self) -> Vec<u8> { self.buffer }

    fn encode_len(
        &mut self,
        len: usize,
    ) {
        assert!(len <= 0xFFFF_FFFF, "Length exceeds maximum value");

        #[allow(
            clippy::cast_possible_truncation,
            reason = "we've asserted that the length is within the bounds"
        )]
        let len = len.cast_signed() as i32;
        self.encode_varint(len);
    }
}

impl Encoder for ByteEncoder {
    fn encode_bool(
        &mut self,
        value: bool,
    ) {
        self.encode_u8(u8::from(value));
    }

    fn encode_i8(
        &mut self,
        value: i8,
    ) {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
    }

    fn encode_i16(
        &mut self,
        value: i16,
    ) {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
    }

    fn encode_i32(
        &mut self,
        value: i32,
    ) {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
    }

    fn encode_i64(
        &mut self,
        value: i64,
    ) {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
    }

    fn encode_i128(
        &mut self,
        value: i128,
    ) {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
    }

    fn encode_u8(
        &mut self,
        value: u8,
    ) {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
    }

    fn encode_u16(
        &mut self,
        value: u16,
    ) {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
    }

    fn encode_u32(
        &mut self,
        value: u32,
    ) {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
    }

    fn encode_u64(
        &mut self,
        value: u64,
    ) {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
    }

    fn encode_u128(
        &mut self,
        value: u128,
    ) {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
    }

    fn encode_f32(
        &mut self,
        value: f32,
    ) {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
    }

    fn encode_f64(
        &mut self,
        value: f64,
    ) {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
    }

    fn encode_option<T: Encode>(
        &mut self,
        value: &Option<T>,
    ) {
        match value {
            Some(v) => {
                v.encode(self);
            }
            None => {
                self.encode_bool(false);
            }
        }
    }

    fn encode_prefixed_option<T: Encode>(
        &mut self,
        value: &Option<T>,
    ) {
        match value {
            Some(v) => {
                self.encode_bool(true);
                v.encode(self);
            }
            None => {
                self.encode_bool(false);
            }
        }
    }

    fn encode_bytes(
        &mut self,
        value: &[u8],
    ) {
        self.encode_len(value.len());
        self.buffer.extend_from_slice(value);
    }

    fn encode_all_bytes(
        &mut self,
        value: &[u8],
    ) {
        self.buffer.extend_from_slice(value);
    }

    fn encode_array<T: Encode>(
        &mut self,
        value: &[T],
    ) {
        self.encode_len(value.len());
        for item in value {
            item.encode(self);
        }
    }

    fn encode_array_with<T, F>(
        &mut self,
        value: &[T],
        mut f: F,
    ) where
        F: FnMut(&mut Self, &T),
    {
        self.encode_len(value.len());
        for item in value {
            f(self, item);
        }
    }

    fn encode_str(
        &mut self,
        value: &str,
    ) {
        self.encode_len(value.len());
        self.buffer.extend_from_slice(value.as_bytes());
    }

    fn encode_varint(
        &mut self,
        value: i32,
    ) {
        let mut value = value.cast_unsigned();
        while value > u32::from(SEGMENT_MASK) {
            let byte = (value & 0xFF) as u8;
            self.encode_u8(byte & SEGMENT_MASK | CONTINUE_MASK);
            value >>= 7;
        }
        let byte = (value & 0xFF) as u8;
        self.encode_u8(byte);
    }

    fn encode_varlong(
        &mut self,
        value: i64,
    ) {
        let mut value = value.cast_unsigned();
        while value > u64::from(SEGMENT_MASK) {
            let byte = (value & 0xFF) as u8;
            self.encode_u8(byte & SEGMENT_MASK | CONTINUE_MASK);
            value >>= 7;
        }
        let byte = (value & 0xFF) as u8;
        self.encode_u8(byte);
    }
}
