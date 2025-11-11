use std::io;

use crate::frame::Frame;
use crate::util::ReadExt as _;

pub struct FrameReader<R: io::Read> {
    inner: R,
}

impl<R: io::Read> FrameReader<R> {
    pub fn new(inner: R) -> Self {
        Self {
            inner,
        }
    }

    pub fn read_frame(&mut self) -> io::Result<(Frame<'static>, usize)> {
        let (len, read) = self.inner.read_len()?;

        let mut data = vec![0; len];
        self.inner.read_exact(&mut data)?;

        Ok((Frame::new_owned(data), read + len))
    }
}
