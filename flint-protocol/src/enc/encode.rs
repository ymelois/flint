//! Encode trait and implementations.

use bytes::{
    BufMut,
    Bytes,
};
use uuid::Uuid;

use crate::error::Error;
use crate::types::{
    Bounded,
    Prefixed,
    VarInt,
};

/// Trait for types that can be encoded into a byte buffer.
pub trait Encode {
    /// Encodes this value into `dst`.
    ///
    /// # Errors
    ///
    /// Returns an error if the value exceeds size bounds.
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error>;
}

#[doc(hidden)]
macro_rules! impl_encode {
    ($type:ident) => {
        paste::item! {
            impl Encode for $type {
                fn encode<B: BufMut>(self, dst: &mut B) -> Result<(), Error> {
                    dst.[<put_ $type>](self);
                    Ok(())
                }
            }
        }
    };
    ($($type:ident),+ $(,)?) => {
        $(impl_encode!($type);)+
    }
}

impl_encode!(u8, u16, u32, u64, u128);
impl_encode!(i8, i16, i32, i64, i128);

impl Encode for () {
    fn encode<B: BufMut>(
        self,
        _dst: &mut B,
    ) -> Result<(), Error> {
        Ok(())
    }
}

impl Encode for bool {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        u8::from(self).encode(dst)
    }
}

impl<T: Encode> Encode for Option<T> {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        match self {
            Some(value) => value.encode(dst)?,
            None => 0_u8.encode(dst)?,
        }
        Ok(())
    }
}

impl<T: Encode> Encode for Prefixed<Option<T>> {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        self.is_some().encode(dst)?;
        if let Some(value) = self.0 {
            value.encode(dst)?;
        }
        Ok(())
    }
}

impl<T: Encode> Encode for Vec<T> {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        let len = self.len();

        if len > u32::MAX as usize {
            return Err(Error::BoundingExceeded {
                max: u32::MAX as usize,
                value: len,
            });
        }

        #[allow(clippy::cast_possible_truncation, reason = "checked above")]
        let varint = VarInt(len as u32);

        varint.encode(dst)?;

        for value in self {
            value.encode(dst)?;
        }

        Ok(())
    }
}

impl Encode for String {
    /// Encodes a VarInt-prefixed UTF-8 string.
    ///
    /// # Errors
    ///
    /// Returns [`Error::BoundingExceeded`] if the string length exceeds
    /// `u32::MAX`.
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        let len = self.len();

        if len > u32::MAX as usize {
            return Err(Error::BoundingExceeded {
                max: u32::MAX as usize,
                value: len,
            });
        }

        #[allow(clippy::cast_possible_truncation, reason = "checked above")]
        let varint = VarInt(len as u32);

        varint.encode(dst)?;
        dst.put(self.as_bytes());
        Ok(())
    }
}

impl<const MAX_LEN: usize> Encode for Bounded<String, MAX_LEN> {
    /// Encodes a VarInt-prefixed UTF-8 string with a compile-time length bound.
    ///
    /// # Errors
    ///
    /// Returns [`Error::BoundingExceeded`] if the string length exceeds
    /// `MAX_LEN`.
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        let len = self.len();

        if len > u32::MAX as usize {
            return Err(Error::BoundingExceeded {
                max: u32::MAX as usize,
                value: len,
            });
        }
        if len > MAX_LEN {
            return Err(Error::BoundingExceeded {
                max: MAX_LEN,
                value: len,
            });
        }

        #[allow(clippy::cast_possible_truncation, reason = "checked above")]
        let varint = VarInt(len as u32);

        varint.encode(dst)?;
        dst.put(self.as_bytes());
        Ok(())
    }
}

impl Encode for Bytes {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        let len = self.len();

        if len > u32::MAX as usize {
            return Err(Error::BoundingExceeded {
                max: u32::MAX as usize,
                value: len,
            });
        }

        #[allow(clippy::cast_possible_truncation, reason = "checked above")]
        let varint = VarInt(len as u32);

        varint.encode(dst)?;
        dst.put(self);
        Ok(())
    }
}

impl<const MAX_LEN: usize> Encode for Bounded<Bytes, MAX_LEN> {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        let len = self.len();

        if len > u32::MAX as usize {
            return Err(Error::BoundingExceeded {
                max: u32::MAX as usize,
                value: len,
            });
        }
        if len > MAX_LEN {
            return Err(Error::BoundingExceeded {
                max: MAX_LEN,
                value: len,
            });
        }

        #[allow(clippy::cast_possible_truncation, reason = "checked above")]
        let varint = VarInt(len as u32);

        varint.encode(dst)?;
        dst.put(self.0);
        Ok(())
    }
}

impl Encode for Uuid {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        self.as_u128().encode(dst)?;
        Ok(())
    }
}
