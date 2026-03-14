//! Encode trait and implementations.

use bytes::{
    BufMut,
    Bytes,
};

use crate::types::{
    Bounded,
    VarInt,
};

/// Trait for types that can be encoded into a byte buffer.
pub trait Encode {
    /// Encode this value into the given buffer.
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    );
}

#[doc(hidden)]
macro_rules! impl_encode {
    ($type:ident) => {
        paste::item! {
            impl Encode for $type {
                fn encode<B: BufMut>(self, dst: &mut B) {
                    dst.[<put_ $type>](self);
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

impl Encode for Bytes {
    /// Encode the byte buffer as a varint length prefix followed by the data.
    ///
    /// # Panics
    ///
    /// Panics if the buffer length exceeds `u32::MAX`.
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) {
        let len = self.len();
        assert!(len < u32::MAX as usize, "buffer length exceeds u32::MAX");

        #[allow(clippy::cast_possible_truncation, reason = "asserted above")]
        let varint = VarInt::new(len as u32);

        varint.encode(dst);
        dst.put(self);
    }
}

impl<const MAX_LEN: usize> Encode for Bounded<Bytes, MAX_LEN> {
    /// Encode the bounded byte buffer as a varint length prefix followed by
    /// the data.
    ///
    /// # Panics
    ///
    /// Panics if the buffer length exceeds `u32::MAX` or `MAX_LEN`.
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) {
        let len = self.len();
        assert!(len < u32::MAX as usize, "buffer length exceeds u32::MAX");
        assert!(len < MAX_LEN, "buffer length exceeds MAX_LEN");

        #[allow(clippy::cast_possible_truncation, reason = "asserted above")]
        let varint = VarInt::new(len as u32);

        varint.encode(dst);
        dst.put(self.0);
    }
}
