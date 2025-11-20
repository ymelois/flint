use super::{
    Decode,
    Decoder,
};
use crate::error::{
    Error,
    Result,
};

const SEGMENT_MASK: u8 = 0b0111_1111;
const CONTINUE_MASK: u8 = 0b1000_0000;

#[derive(Debug)]
pub struct ByteDecoder<'de> {
    data: &'de [u8],
    pos: usize,
}

impl<'de> ByteDecoder<'de> {
    #[must_use]
    pub fn from_slice(data: &'de [u8]) -> Self {
        Self {
            data,
            pos: 0,
        }
    }

    fn remaining(&self) -> usize { self.data.len() - self.pos }

    fn peek(
        &self,
        n: usize,
    ) -> Result<&'de [u8]> {
        let start = self.pos;
        let end = self.pos.checked_add(n).ok_or(Error::UnexpectedEnd)?;

        if end > self.data.len() {
            return Err(Error::UnexpectedEnd);
        }

        Ok(&self.data[start..end])
    }

    fn take(
        &mut self,
        n: usize,
    ) -> Result<&'de [u8]> {
        let start = self.pos;
        let end = self.pos.checked_add(n).ok_or(Error::UnexpectedEnd)?;

        if end > self.data.len() {
            return Err(Error::UnexpectedEnd);
        }

        let slice = &self.data[start..end];
        self.pos = end;

        Ok(slice)
    }

    fn decode_len(&mut self) -> Result<usize> {
        let len = self.decode_varint()?;
        usize::try_from(len).map_err(|_| Error::NegativeLength)
    }
}

impl Decoder for ByteDecoder<'_> {
    fn decode_bool(&mut self) -> Result<bool> {
        let byte = self.take(1)?[0];
        Ok(byte != 0)
    }

    fn decode_i8(&mut self) -> Result<i8> {
        let byte = self.take(1)?[0];
        Ok(i8::from_be_bytes([byte]))
    }

    fn decode_i16(&mut self) -> Result<i16> {
        let bytes = self.take(2)?;
        Ok(i16::from_be_bytes([bytes[0], bytes[1]]))
    }

    fn decode_i32(&mut self) -> Result<i32> {
        let bytes = self.take(4)?;
        Ok(i32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn decode_i64(&mut self) -> Result<i64> {
        let bytes = self.take(8)?;
        Ok(i64::from_be_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]))
    }

    fn decode_i128(&mut self) -> Result<i128> {
        let bytes = self.take(16)?;
        Ok(i128::from_be_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
            bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15],
        ]))
    }

    fn decode_u8(&mut self) -> Result<u8> {
        let byte = self.take(1)?[0];
        Ok(u8::from_be_bytes([byte]))
    }

    fn decode_u16(&mut self) -> Result<u16> {
        let bytes = self.take(2)?;
        Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
    }

    fn decode_u32(&mut self) -> Result<u32> {
        let bytes = self.take(4)?;
        Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn decode_u64(&mut self) -> Result<u64> {
        let bytes = self.take(8)?;
        Ok(u64::from_be_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]))
    }

    fn decode_u128(&mut self) -> Result<u128> {
        let bytes = self.take(16)?;
        Ok(u128::from_be_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
            bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15],
        ]))
    }

    fn decode_f32(&mut self) -> Result<f32> {
        let bytes = self.take(4)?;
        Ok(f32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn decode_f64(&mut self) -> Result<f64> {
        let bytes = self.take(8)?;
        Ok(f64::from_be_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]))
    }

    fn decode_option<T: Decode>(&mut self) -> Result<Option<T>> {
        let optional = self.peek(1)?;

        match optional[0] {
            0 => Ok(None),
            _ => Ok(Some(T::decode(self)?)),
        }
    }

    fn decode_prefixed_option<T: Decode>(&mut self) -> Result<Option<T>> {
        if self.decode_bool()? {
            Ok(Some(T::decode(self)?))
        } else {
            Ok(None)
        }
    }

    fn decode_bytes(&mut self) -> Result<Vec<u8>> {
        let len = self.decode_len()?;
        let bytes = self.take(len)?;
        Ok(bytes.to_vec())
    }

    fn decode_all_bytes(&mut self) -> Result<Vec<u8>> {
        let len = self.remaining();
        let bytes = self.take(len)?;
        Ok(bytes.to_vec())
    }

    fn decode_vec<T: Decode>(&mut self) -> Result<Vec<T>> {
        let len = self.decode_len()?;
        let mut vec = Vec::with_capacity(len);
        for _ in 0..len {
            vec.push(T::decode(self)?);
        }
        Ok(vec)
    }

    fn decode_vec_with<T, F>(
        &mut self,
        mut f: F,
    ) -> Result<Vec<T>>
    where
        F: FnMut(&mut Self) -> Result<T>,
    {
        let len = self.decode_len()?;
        let mut vec = Vec::with_capacity(len);
        for _ in 0..len {
            vec.push(f(self)?);
        }
        Ok(vec)
    }

    fn decode_string(&mut self) -> Result<String> {
        let len = self.decode_len()?;
        let bytes = self.take(len)?;
        str::from_utf8(bytes)
            .map_err(|_| Error::InvalidUtf8)
            .map(str::to_owned)
    }

    fn decode_varint(&mut self) -> Result<i32> {
        let mut value = 0;
        let mut shift = 0;

        for _ in 0..5 {
            let byte = self.take(1)?[0];

            value |= i32::from(byte & SEGMENT_MASK) << shift;
            if (byte & CONTINUE_MASK) == 0 {
                return Ok(value);
            }
            shift += 7;
        }

        Err(Error::InvalidVarint)
    }

    fn decode_varlong(&mut self) -> Result<i64> {
        let mut value = 0;
        let mut shift = 0;

        for _ in 0..10 {
            let byte = self.take(1)?[0];

            value |= i64::from(byte & SEGMENT_MASK) << shift;
            if (byte & CONTINUE_MASK) == 0 {
                return Ok(value);
            }
            shift += 7;
        }

        Err(Error::InvalidVarlong)
    }
}
