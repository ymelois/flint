//! Protocol data frame encoder.

use tokio_util::bytes::BytesMut;
use tokio_util::codec::Encoder;

use super::Error;
use crate::FrameCodec;
use crate::enc::encode::Encode as _;
use crate::types::Frame;

impl Encoder<Frame> for FrameCodec {
    type Error = Error;

    fn encode(
        &mut self,
        frame: Frame,
        dst: &mut BytesMut,
    ) -> Result<(), Self::Error> {
        frame.encode(dst);
        Ok(())
    }
}
