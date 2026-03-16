//! Boolean-prefixed wrapper type.
//!
//! [`Prefixed<T>`] modifies the encode/decode behaviour to write a boolean
//! presence flag before the inner value. For `Prefixed<Option<T>>`, `true`
//! means the value follows; `false` means it is absent.

use std::ops::{
    Deref,
    DerefMut,
};

use serde::{
    Deserialize,
    Deserializer,
    Serialize,
    Serializer,
};

/// A wrapper that encodes/decodes its inner value with a boolean prefix.
///
/// The exact wire format depends on the `Decode`/`Encode` implementation
/// for the specific `T`. For `Prefixed<Option<U>>`, encodes a `bool`
/// followed by `U` if present.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Prefixed<T>(pub T);

impl<T> Deref for Prefixed<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target { &self.0 }
}

impl<T> DerefMut for Prefixed<T> {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 }
}

impl<T> AsRef<T> for Prefixed<T> {
    fn as_ref(&self) -> &T { &self.0 }
}

impl<T> AsMut<T> for Prefixed<T> {
    fn as_mut(&mut self) -> &mut T { &mut self.0 }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Prefixed<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        T::deserialize(deserializer).map(Prefixed)
    }
}

impl<T: Serialize> Serialize for Prefixed<T> {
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
