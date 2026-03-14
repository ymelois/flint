//! Bounded wrapper types.

use std::ops::Deref;

/// A newtype wrapper for `T` which modifies the [`Encode`](crate::Encode) and
/// [`Decode`](crate::Decode) impls to be bounded by some upper limit `MAX`.
/// Implementations are expected to error eagerly if the limit is exceeded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Bounded<T, const MAX: usize>(pub(crate) T);

impl<T, const MAX: usize> Deref for Bounded<T, MAX> {
    type Target = T;

    fn deref(&self) -> &Self::Target { &self.0 }
}

impl<T, const MAX: usize> AsRef<T> for Bounded<T, MAX> {
    fn as_ref(&self) -> &T { &self.0 }
}
