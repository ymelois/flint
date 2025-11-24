use std::io::Result;

use io_ext::AsyncWriteExt as _;
use tokio::io::{
    AsyncWrite,
    AsyncWriteExt as _,
};

use super::Frame;

#[derive(Debug)]
pub struct FrameWriter<W> {
    inner: W,
}

impl<W> FrameWriter<W> {
    pub fn new(inner: W) -> Self {
        Self {
            inner,
        }
    }

    pub fn get_ref(&mut self) -> &W { &self.inner }

    pub fn get_mut(&mut self) -> &mut W { &mut self.inner }
}

impl<W: AsyncWrite + Unpin> FrameWriter<W> {
    pub async fn write_frame<'frame_ref, F: AsRef<Frame<'frame_ref>>>(
        &mut self,
        frame: F,
    ) -> Result<usize> {
        let frame = frame.as_ref();

        if frame.is_legacy() {
            let data = frame.data();

            self.inner.write_all(data).await?;
            self.inner.flush().await?;

            return Ok(data.len());
        }

        let data = frame.data();
        let mut written_bytes = 0;

        written_bytes += self.inner.write_len(data.len()).await?;
        self.inner.write_all(data).await?;
        self.inner.flush().await?;

        Ok(written_bytes + data.len())
    }
}
