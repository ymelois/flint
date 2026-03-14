//! Protocol data frame decoder.

use tokio_util::bytes::BytesMut;
use tokio_util::codec::Decoder;

use super::Error;
use crate::FrameCodec;
use crate::dec::decode::Decode as _;
use crate::types::Frame;

impl Decoder for FrameCodec {
    type Item = Frame;
    type Error = Error;

    fn decode(
        &mut self,
        src: &mut BytesMut,
    ) -> Result<Option<Self::Item>, Self::Error> {
        match Frame::decode(src) {
            Ok(frame) => Ok(Some(frame)),
            Err(Error::Incomplete {
                requested,
                available,
            }) => {
                src.reserve(requested.saturating_sub(available));
                Ok(None)
            }
            Err(err) => Err(err),
        }
    }
}
