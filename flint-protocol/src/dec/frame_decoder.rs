//! Protocol data frame decoder.

use tokio_util::bytes::{
    Buf as _,
    BytesMut,
};
use tokio_util::codec::Decoder;

use super::Error;
use crate::FrameCodec;
use crate::types::{
    Frame,
    VarInt,
    VarIntError,
};

impl Decoder for FrameCodec {
    type Item = Frame;
    type Error = Error;

    fn decode(
        &mut self,
        src: &mut BytesMut,
    ) -> Result<Option<Self::Item>, Self::Error> {
        let varint = match VarInt::decode(src) {
            Ok(res) => res,
            Err(VarIntError::Incomplete) => return Ok(None),
            Err(VarIntError::Invalid) => return Err(Error::InvalidVarInt),
        };

        let varint_size = varint.size() as usize;
        let data_len = varint.value() as usize;

        let frame_len = varint_size.saturating_add(data_len);

        if src.len() < frame_len {
            // Reserve space for the missing frame.
            src.reserve(frame_len.saturating_sub(src.len()));

            return Ok(None);
        }

        let data = src[varint_size..frame_len].to_vec();
        src.advance(frame_len);

        Ok(Some(Frame {
            varint,
            data,
        }))
    }
}
