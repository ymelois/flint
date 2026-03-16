//! Decode trait and implementations.

use bytes::{
    Buf,
    Bytes,
};
use uuid::Uuid;

use crate::error::Error;
use crate::types::{
    Bounded,
    PeekBuf,
    Prefixed,
    VarInt,
};

/// Trait for types that can be decoded from a byte buffer.
pub trait Decode: Sized {
    /// Decode a value from the given buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer does not contain enough bytes or the
    /// encoded data is malformed.
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error>;
}

#[doc(hidden)]
macro_rules! impl_decode {
    ($type:ident) => {
        paste::item! {
            impl Decode for $type {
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

impl Decode for () {
    fn decode<B: Buf>(_src: &mut B) -> Result<Self, Error> { Ok(()) }
}

impl Decode for bool {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        u8::decode(src).map(|value| value != 0)
    }
}

impl<T: Decode> Decode for Option<T> {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        let mut peek = PeekBuf::new(src);

        let value = match u8::decode(&mut peek)? {
            0 => None,
            _ => Some(T::decode(&mut peek)?),
        };

        src.advance(peek.consumed());
        Ok(value)
    }
}

impl<T: Decode> Decode for Prefixed<Option<T>> {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        let mut peek = PeekBuf::new(src);

        let value = if bool::decode(&mut peek)? {
            Some(T::decode(&mut peek)?)
        } else {
            None
        };

        src.advance(peek.consumed());
        Ok(Prefixed(value))
    }
}

impl<T: Decode> Decode for Vec<T> {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        let mut peek = PeekBuf::new(src);

        let varint = VarInt::decode(&mut peek)?;
        let len = varint.0 as usize;

        if peek.remaining() < size_of::<T>().saturating_mul(len) {
            return Err(Error::Incomplete {
                requested: size_of::<T>()
                    .saturating_mul(len)
                    .saturating_add(peek.consumed()),
                available: src.remaining(),
            });
        }

        let mut vec = Vec::with_capacity(len);

        for _ in 0..len {
            let value = T::decode(&mut peek)?;
            vec.push(value);
        }

        src.advance(peek.consumed());
        Ok(vec)
    }
}

impl Decode for String {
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

        let bytes = peek.copy_to_bytes(len);
        let string = String::from_utf8(bytes.to_vec())?;

        src.advance(peek.consumed());
        Ok(string)
    }
}

impl<const MAX_LEN: usize> Decode for Bounded<String, MAX_LEN> {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        let mut peek = PeekBuf::new(src);

        let varint = Bounded::<VarInt, MAX_LEN>::decode(&mut peek)?;
        let len = varint.0.0 as usize;

        if peek.remaining() < len {
            return Err(Error::Incomplete {
                requested: len.saturating_add(peek.consumed()),
                available: src.remaining(),
            });
        }

        let bytes = peek.copy_to_bytes(len);
        let string = String::from_utf8(bytes.to_vec())?;

        src.advance(peek.consumed());
        Ok(Bounded(string))
    }
}

impl Decode for Bytes {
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

        src.advance(peek.consumed());
        Ok(data)
    }
}

impl<const MAX_LEN: usize> Decode for Bounded<Bytes, MAX_LEN> {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        let mut peek = PeekBuf::new(src);

        let varint = Bounded::<VarInt, MAX_LEN>::decode(&mut peek)?;
        let len = varint.0.0 as usize;

        if peek.remaining() < len {
            return Err(Error::Incomplete {
                requested: len.saturating_add(peek.consumed()),
                available: src.remaining(),
            });
        }

        let data = peek.copy_to_bytes(len);

        src.advance(peek.consumed());
        Ok(Bounded(data))
    }
}

impl Decode for Uuid {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        let value = u128::decode(src)?;
        Ok(Uuid::from_u128(value))
    }
}
