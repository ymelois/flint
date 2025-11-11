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

    pub fn write_frame<'frame_ref, F: AsRef<Frame<'frame_ref>>>(
        &mut self,
        frame: F,
    ) -> io::Result<usize> {
        let frame = frame.as_ref();

        let data = frame.data();
        let mut written_bytes = 0;

        written_bytes += self.inner.write_len(data.len())?;
        self.inner.write_all(data)?;

        Ok(written_bytes + data.len())
    }
}
