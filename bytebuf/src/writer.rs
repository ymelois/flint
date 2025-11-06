use alloc::string::String;
use alloc::vec::Vec;
use core::ops;

use super::{
    CONTINUE_MASK,
    SEGMENT_MASK,
};

/// Byte buffer writer.
pub struct ByteBufWriter {
    buf: Vec<u8>,
}

impl ByteBufWriter {
    /// Creates a new `ByteBufWriter` from a byte vector.
    #[must_use]
    #[inline]
    pub const fn new(buf: Vec<u8>) -> Self {
        ByteBufWriter {
            buf,
        }
    }

    /// Returns the length of the buffer.
    #[must_use]
    #[inline]
    pub const fn len(&self) -> usize { self.buf.len() }

    /// Returns whether the buffer is empty.
    #[must_use]
    #[inline]
    pub const fn is_empty(&self) -> bool { self.buf.is_empty() }

    /// Returns the capacity of the buffer.
    #[must_use]
    #[inline]
    pub const fn capacity(&self) -> usize { self.buf.capacity() }

    /// Reserves additional capacity for the buffer.
    #[inline]
    pub fn reserve(
        &mut self,
        additional: usize,
    ) {
        self.buf.reserve(additional);
    }

    /// Returns a slice of the buffer.
    #[must_use]
    #[inline]
    pub fn as_slice(&self) -> &[u8] { self.buf.as_slice() }

    /// Returns a mutable slice of the buffer.
    #[must_use]
    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [u8] { self.buf.as_mut_slice() }

    /// Returns the underlying buffer.
    #[must_use]
    #[inline]
    pub fn into_inner(self) -> Vec<u8> { self.buf }

    /// Writes a slice of bytes to the buffer.
    #[inline]
    pub fn write_bytes(
        &mut self,
        bytes: &[u8],
    ) {
        self.buf.extend_from_slice(bytes);
    }

    /// Writes a boolean to the buffer.
    #[inline]
    pub fn write_bool(
        &mut self,
        value: bool,
    ) {
        self.buf.push(u8::from(value));
    }

    /// Writes a single u8 to the buffer.
    #[inline]
    pub fn write_u8(
        &mut self,
        value: u8,
    ) {
        self.buf.push(value);
    }

    /// Writes a single i8 to the buffer.
    #[inline]
    pub fn write_i8(
        &mut self,
        value: i8,
    ) {
        self.buf.push(value.cast_unsigned());
    }

    /// Writes a big-endian u16 to the buffer.
    #[inline]
    pub fn write_u16(
        &mut self,
        value: u16,
    ) {
        self.buf.extend_from_slice(&value.to_be_bytes());
    }

    /// Writes a big-endian i16 to the buffer.
    #[inline]
    pub fn write_i16(
        &mut self,
        value: i16,
    ) {
        self.buf.extend_from_slice(&value.to_be_bytes());
    }

    /// Writes a big-endian i32 to the buffer.
    #[inline]
    pub fn write_i32(
        &mut self,
        value: i32,
    ) {
        self.buf.extend_from_slice(&value.to_be_bytes());
    }

    /// Writes a big-endian i64 to the buffer.
    #[inline]
    pub fn write_i64(
        &mut self,
        value: i64,
    ) {
        self.buf.extend_from_slice(&value.to_be_bytes());
    }

    /// Writes a big-endian u128 to the buffer.
    #[inline]
    pub fn write_u128(
        &mut self,
        value: u128,
    ) {
        self.buf.extend_from_slice(&value.to_be_bytes());
    }

    /// Writes a big-endian f32 to the buffer.
    #[inline]
    pub fn write_f32(
        &mut self,
        value: f32,
    ) {
        self.buf.extend_from_slice(&value.to_be_bytes());
    }

    /// Writes a big-endian f64 to the buffer.
    #[inline]
    pub fn write_f64(
        &mut self,
        value: f64,
    ) {
        self.buf.extend_from_slice(&value.to_be_bytes());
    }

    /// Writes a variable-length u32 to the buffer.
    #[inline]
    pub fn write_varint(
        &mut self,
        value: i32,
    ) {
        let mut value = value.cast_unsigned();
        while value > u32::from(SEGMENT_MASK) {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "truncate the value to fit into a byte"
            )]
            let byte = value as u8;
            self.write_u8(byte & SEGMENT_MASK | CONTINUE_MASK);
            value >>= 7;
        }
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "truncate the value to fit into a byte"
        )]
        let byte = value as u8;
        self.write_u8(byte & SEGMENT_MASK);
    }

    /// Writes a variable-length u64 to the buffer.
    #[inline]
    pub fn write_varlong(
        &mut self,
        value: i64,
    ) {
        let mut value = value.cast_unsigned();
        while value > u64::from(SEGMENT_MASK) {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "truncate the value to fit into a byte"
            )]
            let byte = value as u8;
            self.write_u8(byte & SEGMENT_MASK | CONTINUE_MASK);
            value >>= 7;
        }
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "truncate the value to fit into a byte"
        )]
        let byte = value as u8;
        self.write_u8(byte & SEGMENT_MASK);
    }

    /// Writes a value to the buffer.
    pub fn write<T: ByteBufWrite>(
        &mut self,
        value: T,
    ) {
        ByteBufWrite::write(&value, self);
    }
}

impl ops::Deref for ByteBufWriter {
    type Target = Vec<u8>;

    #[inline]
    fn deref(&self) -> &Self::Target { &self.buf }
}

impl ops::DerefMut for ByteBufWriter {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.buf }
}

impl AsRef<[u8]> for ByteBufWriter {
    #[inline]
    fn as_ref(&self) -> &[u8] { &self.buf }
}

impl AsMut<[u8]> for ByteBufWriter {
    #[inline]
    fn as_mut(&mut self) -> &mut [u8] { &mut self.buf }
}

pub trait ByteBufWrite: Sized {
    /// Writes a value to the buffer.
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    );
}

impl ByteBufWrite for bool {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        writer.write_bool(*self);
    }
}

impl ByteBufWrite for u8 {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        writer.write_u8(*self);
    }
}

impl ByteBufWrite for i8 {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        writer.write_i8(*self);
    }
}

impl ByteBufWrite for u16 {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        writer.write_u16(*self);
    }
}

impl ByteBufWrite for i16 {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        writer.write_i16(*self);
    }
}

impl ByteBufWrite for i32 {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        writer.write_i32(*self);
    }
}

impl ByteBufWrite for i64 {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        writer.write_i64(*self);
    }
}

impl ByteBufWrite for u128 {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        writer.write_u128(*self);
    }
}

impl ByteBufWrite for f32 {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        writer.write_f32(*self);
    }
}

impl ByteBufWrite for f64 {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        writer.write_f64(*self);
    }
}

impl<T> ByteBufWrite for &T
where
    T: ByteBufWrite,
{
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        (**self).write(writer);
    }
}

impl<T> ByteBufWrite for &mut T
where
    T: ByteBufWrite,
{
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        (**self).write(writer);
    }
}

impl<T> ByteBufWrite for Option<T>
where
    T: ByteBufWrite,
{
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        match self {
            Some(value) => value.write(writer),
            None => writer.write_u8(0),
        }
    }
}

impl<const N: usize> ByteBufWrite for &[u8; N] {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_possible_wrap,
            reason = "Vec should never exceed i32::MAX elements"
        )]
        writer.write_varint(self.len() as i32);

        writer.write_bytes(*self);
    }
}

impl<T> ByteBufWrite for &[T]
where
    T: ByteBufWrite,
{
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_possible_wrap,
            reason = "Vec should never exceed i32::MAX elements"
        )]
        writer.write_varint(self.len() as i32);

        for item in *self {
            item.write(writer);
        }
    }
}

impl<T> ByteBufWrite for Vec<T>
where
    T: ByteBufWrite,
{
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        self.as_slice().write(writer);
    }
}

impl ByteBufWrite for &str {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        let bytes = self.as_bytes();

        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_possible_wrap,
            reason = "String length should never exceed i32::MAX"
        )]
        writer.write_varint(bytes.len() as i32);
        writer.write_bytes(bytes);
    }
}

impl ByteBufWrite for String {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        self.as_str().write(writer);
    }
}

#[cfg(feature = "json")]
impl ByteBufWrite for json::JsonValue {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        self.dump().write(writer);
    }
}

impl ByteBufWrite for uuid::Uuid {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        writer.write_u128(self.as_u128());
    }
}
