//! Protocol data frame.

use bytes::{
    Buf,
    BufMut,
    Bytes,
};

use crate::dec::{
    Decode,
    Error as DecodeError,
};
use crate::enc::Encode;
use crate::types::Bounded;

/// A length-prefixed protocol data frame wrapping [`Bounded<Bytes>`].
///
/// The payload size is bounded to 2 MB (`1 << 21` bytes), the maximum frame
/// size imposed by the Minecraft protocol.
#[derive(Debug)]
pub struct Frame(pub(crate) Bounded<Bytes, { 1 << 21 }>);

impl Decode<'_> for Frame {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, DecodeError> {
        let data = Bounded::<Bytes, { 1 << 21 }>::decode(src)?;

        Ok(Frame(data))
    }
}

impl Encode for Frame {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) {
        self.0.encode(dst);
    }
}
