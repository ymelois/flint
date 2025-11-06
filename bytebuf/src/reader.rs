#[cfg(feature = "alloc")]
use alloc::string::String;
#[cfg(feature = "alloc")]
use alloc::vec;
#[cfg(feature = "alloc")]
use alloc::vec::Vec;
use core::ops;

use super::{
    CONTINUE_MASK,
    SEGMENT_MASK,
};
use crate::error::{
    BufError,
    Result,
};

/// Byte buffer reader.
pub struct ByteBufReader<'buf> {
    buf: &'buf [u8],
    pos: usize,
}

impl<'buf> ByteBufReader<'buf> {
    /// Creates a new `ByteBufReader` from a byte slice.
    #[must_use]
    #[inline]
    pub const fn new(buf: &'buf [u8]) -> Self {
        ByteBufReader {
            buf,
            pos: 0,
        }
    }

    /// Returns the current position of the reader.
    #[must_use]
    #[inline]
    pub const fn position(&self) -> usize { self.pos }

    /// Returns the remaining bytes in the buffer.
    #[must_use]
    #[inline]
    pub const fn len(&self) -> usize { self.buf.len().saturating_sub(self.pos) }

    /// Returns whether the reader is at the end of the buffer.
    #[must_use]
    #[inline]
    pub const fn is_empty(&self) -> bool { self.pos >= self.buf.len() }

    /// Resets the reader to the beginning of the buffer.
    #[inline]
    pub const fn reset(&mut self) { self.pos = 0; }

    /// Advances the reader by the specified amount.
    ///
    /// # Errors
    ///
    /// Returns an error if the requested amount exceeds the remaining bytes in
    /// the buffer.
    #[inline]
    pub fn advance(
        &mut self,
        amount: usize,
    ) -> Result<()> {
        let end = self.pos + amount;
        if end > self.buf.len() {
            return Err(BufError::Eof);
        }
        self.pos = end;
        Ok(())
    }

    /// Peeks at the next byte in the buffer without advancing the reader.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer is empty.
    #[inline]
    pub fn peek(
        &self,
        amount: usize,
    ) -> Result<&'buf [u8]> {
        let start = self.pos;
        let end = start + amount;
        if end > self.buf.len() {
            return Err(BufError::Eof);
        }
        Ok(&self.buf[start..end])
    }

    /// Takes a slice of the buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the requested amount exceeds the remaining bytes in
    /// the buffer.
    #[inline]
    pub fn take(
        &mut self,
        amount: usize,
    ) -> Result<&'buf [u8]> {
        let start = self.pos;
        let end = start + amount;
        if end > self.buf.len() {
            return Err(BufError::Eof);
        }
        self.pos = end;
        Ok(&self.buf[start..end])
    }

    /// Reads a slice of the buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the requested amount exceeds the remaining bytes in
    /// the buffer.
    #[inline]
    pub fn read_exact(
        &mut self,
        buf: &mut [u8],
    ) -> Result<()> {
        let src = self.take(buf.len())?;
        buf.copy_from_slice(src);
        Ok(())
    }

    /// Reads a boolean from the buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer is empty.
    #[inline]
    pub fn read_bool(&mut self) -> Result<bool> {
        let byte = self.take(1)?;
        Ok(byte[0] != 0)
    }

    /// Reads a single u8 from the buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer is empty.
    #[inline]
    pub fn read_u8(&mut self) -> Result<u8> {
        let byte = self.take(1)?;
        Ok(byte[0])
    }

    /// Reads a single i8 from the buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer is empty.
    #[inline]
    pub fn read_i8(&mut self) -> Result<i8> {
        let byte = self.take(1)?;
        Ok(byte[0].cast_signed())
    }

    /// Reads a big-endian u16 from the buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer is empty.
    #[inline]
    pub fn read_u16(&mut self) -> Result<u16> {
        let mut buf = [0_u8; 2];
        self.read_exact(&mut buf)?;
        Ok(u16::from_be_bytes(buf))
    }

    /// Reads a big-endian i16 from the buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer is empty.
    #[inline]
    pub fn read_i16(&mut self) -> Result<i16> {
        let mut buf = [0_u8; 2];
        self.read_exact(&mut buf)?;
        Ok(i16::from_be_bytes(buf))
    }

    /// Reads a big-endian i32 from the buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer is empty.
    #[inline]
    pub fn read_i32(&mut self) -> Result<i32> {
        let mut buf = [0_u8; 4];
        self.read_exact(&mut buf)?;
        Ok(i32::from_be_bytes(buf))
    }

    /// Reads a big-endian i64 from the buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer is empty.
    #[inline]
    pub fn read_i64(&mut self) -> Result<i64> {
        let mut buf = [0_u8; 8];
        self.read_exact(&mut buf)?;
        Ok(i64::from_be_bytes(buf))
    }

    /// Reads a big-endian u128 from the buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer is empty.
    #[inline]
    pub fn read_u128(&mut self) -> Result<u128> {
        let mut buf = [0_u8; 16];
        self.read_exact(&mut buf)?;
        Ok(u128::from_be_bytes(buf))
    }

    /// Reads a big-endian f32 from the buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer is empty.
    #[inline]
    pub fn read_f32(&mut self) -> Result<f32> {
        let mut buf = [0_u8; 4];
        self.read_exact(&mut buf)?;
        Ok(f32::from_be_bytes(buf))
    }

    /// Reads a big-endian f64 from the buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer is empty.
    #[inline]
    pub fn read_f64(&mut self) -> Result<f64> {
        let mut buf = [0_u8; 8];
        self.read_exact(&mut buf)?;
        Ok(f64::from_be_bytes(buf))
    }

    /// Reads a variable-length i32 integer from the buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer is empty or if the integer is malformed.
    #[inline]
    pub fn read_varint(&mut self) -> Result<i32> {
        let mut value: u32 = 0;
        let mut shift = 0;
        for _ in 0..5 {
            let byte = self.read_u8()?;
            value |= u32::from(byte & SEGMENT_MASK) << shift;
            if (byte & CONTINUE_MASK) == 0 {
                return Ok(value.cast_signed());
            }
            shift += 7;
        }
        Err(BufError::Malformed)
    }

    /// Reads a variable-length i64 integer from the buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer is empty or if the integer is malformed.
    #[inline]
    pub fn read_varlong(&mut self) -> Result<i64> {
        let mut value: u64 = 0;
        let mut shift = 0;
        for _ in 0..10 {
            let byte = self.read_u8()?;
            value |= u64::from(byte & SEGMENT_MASK) << shift;
            if (byte & CONTINUE_MASK) == 0 {
                return Ok(value.cast_signed());
            }
            shift += 7;
        }
        Err(BufError::Malformed)
    }

    /// Reads a value from the buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer is empty or if the value is malformed.
    #[inline]
    pub fn read<T: ByteBufRead>(&mut self) -> Result<T> { ByteBufRead::read(self) }
}

impl ops::Deref for ByteBufReader<'_> {
    type Target = [u8];

    #[inline]
    fn deref(&self) -> &Self::Target { &self.buf[self.pos..] }
}

impl AsRef<[u8]> for ByteBufReader<'_> {
    #[inline]
    fn as_ref(&self) -> &[u8] { &self.buf[self.pos..] }
}

pub trait ByteBufRead: Sized {
    /// Reads a value from the buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer is empty or if the value is malformed.
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self>;
}

impl ByteBufRead for bool {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self> { reader.read_bool() }
}

impl ByteBufRead for u8 {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self> { reader.read_u8() }
}

impl ByteBufRead for i8 {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self> { reader.read_i8() }
}

impl ByteBufRead for u16 {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self> { reader.read_u16() }
}

impl ByteBufRead for i16 {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self> { reader.read_i16() }
}

impl ByteBufRead for i32 {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self> { reader.read_i32() }
}

impl ByteBufRead for i64 {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self> { reader.read_i64() }
}

impl ByteBufRead for u128 {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self> { reader.read_u128() }
}

impl ByteBufRead for f32 {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self> { reader.read_f32() }
}

impl ByteBufRead for f64 {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self> { reader.read_f64() }
}

impl<T> ByteBufRead for Option<T>
where
    T: ByteBufRead,
{
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self> {
        let optional = reader.peek(1)?;

        if optional[0] == 0 {
            Ok(None)
        } else {
            let value = T::read(reader)?;
            Ok(Some(value))
        }
    }
}

impl<const N: usize> ByteBufRead for [u8; N] {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self> {
        let len = reader.read_varint()?;
        let len = if len < 0 {
            return Err(BufError::NegativeLength);
        } else {
            len.cast_unsigned() as usize
        };

        if len != N {
            return Err(BufError::UnexpectedLength(len));
        }

        let mut array = [0_u8; N];
        reader.read_exact(&mut array)?;

        Ok(array)
    }
}

#[cfg(feature = "alloc")]
impl<T> ByteBufRead for Vec<T>
where
    T: ByteBufRead + 'static,
{
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self> {
        use core::any::TypeId;

        let len = reader.read_varint()?;
        let len = if len < 0 {
            return Err(BufError::NegativeLength);
        } else {
            len.cast_unsigned() as usize
        };

        if TypeId::of::<T>() == TypeId::of::<u8>() {
            let mut bytes = vec![0; len];
            reader.read_exact(&mut bytes)?;

            let ptr = bytes.as_mut_ptr();
            let length = bytes.len();
            let capacity = bytes.capacity();

            core::mem::forget(bytes);

            // SAFETY: We proved T == u8 via TypeId
            let vec = unsafe { Vec::from_raw_parts(ptr.cast::<T>(), length, capacity) };

            Ok(vec)
        } else {
            let mut vec = Vec::with_capacity(len);

            for _ in 0..len {
                let item = T::read(reader)?;
                vec.push(item);
            }

            Ok(vec)
        }
    }
}

#[cfg(feature = "alloc")]
impl ByteBufRead for String {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self> {
        let len = reader.read_varint()?;
        let len = if len < 0 {
            return Err(BufError::NegativeLength);
        } else {
            len.cast_unsigned() as usize
        };

        let mut bytes = vec![0; len];
        reader.read_exact(&mut bytes)?;

        let string = String::from_utf8(bytes).map_err(|_| BufError::InvalidUtf8)?;

        Ok(string)
    }
}

#[cfg(feature = "json")]
impl ByteBufRead for json::JsonValue {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self> {
        let len = reader.read_varint()?;
        let len = if len < 0 {
            return Err(BufError::NegativeLength);
        } else {
            len.cast_unsigned() as usize
        };

        let mut bytes = vec![0; len];
        reader.read_exact(&mut bytes)?;

        let raw = str::from_utf8(&bytes).map_err(|_| BufError::InvalidUtf8)?;
        let json = json::parse(raw).map_err(|_| BufError::InvalidJson)?;

        Ok(json)
    }
}

impl ByteBufRead for uuid::Uuid {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self, BufError> {
        reader.read_u128().map(Self::from_u128)
    }
}
