use std::io::Result;

use io_ext::AsyncReadVarint as _;
use tokio::io::{
    AsyncRead,
    AsyncReadExt as _,
};

use super::Frame;

#[derive(Debug)]
pub struct FrameReader<R> {
    inner: R,
}

impl<R> FrameReader<R> {
    pub fn new(inner: R) -> Self {
        Self {
            inner,
        }
    }

    pub fn get_ref(&mut self) -> &R { &self.inner }

    pub fn get_mut(&mut self) -> &mut R { &mut self.inner }
}

impl<R: AsyncRead + Unpin> FrameReader<R> {
    pub async fn read_frame(&mut self) -> Result<(Frame<'static>, usize)> {
        let (len, read) = self.inner.read_len().await?;

        let mut data = vec![0; len];
        self.inner.read_exact(&mut data).await?;

        Ok((Frame::new_owned(data), read + len))
    }
}
