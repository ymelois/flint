//! Protocol data frame encoder.

use tokio_util::bytes::{
    BufMut as _,
    BytesMut,
};
use tokio_util::codec::Encoder;

use super::Error;
use crate::FrameCodec;
use crate::types::Frame;

impl Encoder<Frame> for FrameCodec {
    type Error = Error;

    fn encode(
        &mut self,
        frame: Frame,
        dst: &mut BytesMut,
    ) -> Result<(), Self::Error> {
        let data = frame.data;
        let data_len = data.len();

        let varint = frame.varint;
        let varint_size = varint.size() as usize;

        dst.reserve(varint_size.saturating_add(data_len));

        varint.encode(dst);
        dst.put_slice(&data);

        Ok(())
    }
}
