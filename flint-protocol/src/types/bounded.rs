//! Bounded wrapper types.

use std::ops::{
    Deref,
    DerefMut,
};

use bytes::{
    Buf,
    Bytes,
};

/// A newtype wrapper for `T` which modifies the [`Encode`](crate::Encode) and
/// [`Decode`](crate::Decode) impls to be bounded by some upper limit `MAX`.
/// Implementations are expected to error eagerly if the limit is exceeded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Bounded<T, const MAX: usize>(pub(crate) T);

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
