//! Bounded wrapper types.

use std::ops::{
    Deref,
    DerefMut,
};

use bytes::{
    Buf,
    Bytes,
};
use serde::{
    Deserialize,
    Deserializer,
    Serialize,
    Serializer,
};

/// A newtype wrapper for `T` whose [`Encode`](crate::enc::Encode) and
/// [`Decode`](crate::dec::Decode) impls enforce an upper limit `MAX`.
/// Implementations error eagerly if the limit is exceeded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Bounded<T, const MAX: usize>(pub T);

impl<T, const MAX: usize> Deref for Bounded<T, MAX> {
    type Target = T;

    fn deref(&self) -> &Self::Target { &self.0 }
}

impl<T, const MAX: usize> DerefMut for Bounded<T, MAX> {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 }
}

impl<T, const MAX: usize> AsRef<T> for Bounded<T, MAX> {
    fn as_ref(&self) -> &T { &self.0 }
}

impl<T, const MAX: usize> AsMut<T> for Bounded<T, MAX> {
    fn as_mut(&mut self) -> &mut T { &mut self.0 }
}

impl<T: PartialEq, const MAX: usize> PartialEq<T> for Bounded<T, MAX> {
    fn eq(
        &self,
        other: &T,
    ) -> bool {
        self.0.eq(other)
    }
}

impl<T: PartialOrd, const MAX: usize> PartialOrd<T> for Bounded<T, MAX> {
    fn partial_cmp(
        &self,
        other: &T,
    ) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(other)
    }
}

/// Trait for types whose length can be measured.
///
/// Used by [`Bounded`]'s `Deserialize` impl to reject values that exceed the
/// compile-time limit after deserialization.
pub trait Len {
    /// Returns the number of elements or bytes in this value.
    fn len(&self) -> usize;
}

impl Len for String {
    fn len(&self) -> usize { self.len() }
}

impl Len for Bytes {
    fn len(&self) -> usize { self.len() }
}

impl<T> Len for Vec<T> {
    fn len(&self) -> usize { self.len() }
}

impl<'de, T: Deserialize<'de> + Len, const MAX: usize> Deserialize<'de> for Bounded<T, MAX> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = T::deserialize(deserializer)?;
        if value.len() > MAX {
            return Err(serde::de::Error::custom(format_args!(
                "length {} exceeds maximum of {MAX}",
                value.len()
            )));
        }
        Ok(Bounded(value))
    }
}

impl<T: Serialize, const MAX: usize> Serialize for Bounded<T, MAX> {
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.0.serialize(serializer)
    }
}

impl<const MAX: usize> Buf for Bounded<Bytes, MAX> {
    fn remaining(&self) -> usize { self.0.remaining() }
    fn chunk(&self) -> &[u8] { self.0.chunk() }
    fn advance(
        &mut self,
        cnt: usize,
    ) {
        self.0.advance(cnt);
    }
}
