//! Decode trait and implementations.

use bytes::{
    Buf,
    Bytes,
};

use super::Error;
use crate::types::{
    Bounded,
    PeekBuf,
    VarInt,
};

/// Trait for types that can be decoded from a byte buffer.
pub trait Decode<'buf>: Sized {
    /// Decode a value from the given buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer does not contain enough bytes or the
    /// encoded data is malformed.
    fn decode<B: Buf + 'buf>(src: &mut B) -> Result<Self, Error>;
}

#[doc(hidden)]
macro_rules! impl_decode {
    ($type:ident) => {
        paste::item! {
            impl Decode<'_> for $type {
                fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
                    if src.remaining() < size_of::<$type>() {
                        return Err(Error::Incomplete {
                            requested: size_of::<$type>(),
                            available: src.remaining(),
                        });
                    }
                    Ok(src.[<get_ $type>]())
                }
            }
        }
    };
    ($($type:ident),+ $(,)?) => {
        $(impl_decode!($type);)+
    };
}

impl_decode!(u8, u16, u32, u64, u128);
impl_decode!(i8, i16, i32, i64, i128);

impl Decode<'_> for Bytes {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        let mut peek = PeekBuf::new(src);

        let varint = VarInt::decode(&mut peek)?;
        let len = varint.0 as usize;

        if peek.remaining() < len {
            return Err(Error::Incomplete {
                requested: len.saturating_add(peek.consumed()),
                available: src.remaining(),
            });
        }

        let data = peek.copy_to_bytes(len);

        peek.commit();
        Ok(data)
    }
}

impl<const MAX_LEN: usize> Decode<'_> for Bounded<Bytes, MAX_LEN> {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        let mut peek = PeekBuf::new(src);

        let varint = VarInt::decode(&mut peek)?;
        let len = varint.0 as usize;

        if len > MAX_LEN {
            return Err(Error::BoundingExceeded {
                max: MAX_LEN,
                len,
            });
        }

        if peek.remaining() < len {
            return Err(Error::Incomplete {
                requested: len.saturating_add(peek.consumed()),
                available: src.remaining(),
            });
        }

        let data = peek.copy_to_bytes(len);

        peek.commit();
        Ok(Bounded(data))
    }
}
