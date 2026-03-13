use super::Encoder;
use crate::error::Error;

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
    ) -> Result<(), Error> {
        let len = i32::try_from(len).map_err(|_| Error::InvalidLength)?;
        self.encode_varint(len)?;

        Ok(())
    }
}

impl Encoder for ByteEncoder {
    fn encode_bool(
        &mut self,
        value: bool,
    ) -> Result<(), Error> {
        self.encode_u8(u8::from(value))
    }

    fn encode_i8(
        &mut self,
        value: i8,
    ) -> Result<(), Error> {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
        Ok(())
    }

    fn encode_i16(
        &mut self,
        value: i16,
    ) -> Result<(), Error> {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
        Ok(())
    }

    fn encode_i32(
        &mut self,
        value: i32,
    ) -> Result<(), Error> {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
        Ok(())
    }

    fn encode_i64(
        &mut self,
        value: i64,
    ) -> Result<(), Error> {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
        Ok(())
    }

    fn encode_i128(
        &mut self,
        value: i128,
    ) -> Result<(), Error> {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
        Ok(())
    }

    fn encode_u8(
        &mut self,
        value: u8,
    ) -> Result<(), Error> {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
        Ok(())
    }

    fn encode_u16(
        &mut self,
        value: u16,
    ) -> Result<(), Error> {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
        Ok(())
    }

    fn encode_u32(
        &mut self,
        value: u32,
    ) -> Result<(), Error> {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
        Ok(())
    }

    fn encode_u64(
        &mut self,
        value: u64,
    ) -> Result<(), Error> {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
        Ok(())
    }

    fn encode_u128(
        &mut self,
        value: u128,
    ) -> Result<(), Error> {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
        Ok(())
    }

    fn encode_f32(
        &mut self,
        value: f32,
    ) -> Result<(), Error> {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
        Ok(())
    }

    fn encode_f64(
        &mut self,
        value: f64,
    ) -> Result<(), Error> {
        self.buffer
            .extend_from_slice(value.to_be_bytes().as_slice());
        Ok(())
    }

    fn encode_option_with<T, F>(
        &mut self,
        value: &Option<T>,
        mut f: F,
    ) -> Result<(), Error>
    where
        Self: Sized,
        F: FnMut(&mut Self, &T) -> Result<(), Error>,
    {
        match value {
            Some(v) => f(self, v)?,
            None => self.encode_bool(false)?,
        }
        Ok(())
    }

    fn encode_prefixed_option_with<T, F>(
        &mut self,
        value: &Option<T>,
        mut f: F,
    ) -> Result<(), Error>
    where
        Self: Sized,
        F: FnMut(&mut Self, &T) -> Result<(), Error>,
    {
        match value {
            Some(v) => {
                self.encode_bool(true)?;
                f(self, v)?;
            }
            None => self.encode_bool(false)?,
        }

        Ok(())
    }

    fn encode_bytes(
        &mut self,
        value: &[u8],
    ) -> Result<(), Error> {
        self.encode_len(value.len())?;
        self.buffer.extend_from_slice(value);
        Ok(())
    }

    fn encode_all_bytes(
        &mut self,
        value: &[u8],
    ) -> Result<(), Error> {
        self.buffer.extend_from_slice(value);
        Ok(())
    }

    fn encode_slice_with<T, F>(
        &mut self,
        value: &[T],
        mut f: F,
    ) -> Result<(), Error>
    where
        F: FnMut(&mut Self, &T) -> Result<(), Error>,
    {
        self.encode_len(value.len())?;
        for item in value {
            f(self, item)?;
        }
        Ok(())
    }

    fn encode_str(
        &mut self,
        value: &str,
    ) -> Result<(), Error> {
        self.encode_len(value.len())?;
        self.buffer.extend_from_slice(value.as_bytes());
        Ok(())
    }

    fn encode_varint(
        &mut self,
        value: i32,
    ) -> Result<(), Error> {
        let mut value = value.cast_unsigned();
        while value > u32::from(SEGMENT_MASK) {
            let byte = (value & 0xFF) as u8;
            self.encode_u8(byte & SEGMENT_MASK | CONTINUE_MASK)?;
            value >>= 7;
        }
        let byte = (value & 0xFF) as u8;
        self.encode_u8(byte)?;
        Ok(())
    }

    fn encode_varlong(
        &mut self,
        value: i64,
    ) -> Result<(), Error> {
        let mut value = value.cast_unsigned();
        while value > u64::from(SEGMENT_MASK) {
            let byte = (value & 0xFF) as u8;
            self.encode_u8(byte & SEGMENT_MASK | CONTINUE_MASK)?;
            value >>= 7;
        }
        let byte = (value & 0xFF) as u8;
        self.encode_u8(byte)?;
        Ok(())
    }
}
