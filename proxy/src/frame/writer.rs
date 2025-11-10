use std::io;

use crate::frame::Frame;
use crate::util::WriteExt as _;

pub struct FrameWriter<W: io::Write> {
    inner: W,
}

impl<W: io::Write> FrameWriter<W> {
    pub fn new(inner: W) -> Self {
        Self {
            inner,
        }
    }

    pub fn write_frame(
        &mut self,
        frame: &Frame,
    ) -> io::Result<usize> {
        let data = frame.data.as_slice();
        let mut written_bytes = 0;

        written_bytes += self.inner.write_len(data.len())?;
        self.inner.write_all(data)?;

        Ok(written_bytes + data.len())
    }
}
