use std::io::{
    Read,
    Result,
};
use std::pin::Pin;
use std::task::{
    Context,
    Poll,
};

use cipher::generic_array::GenericArray;
use cipher::{
    BlockDecryptMut as _,
    KeyIvInit as _,
};
use tokio::io::{
    AsyncRead,
    ReadBuf,
};

type Aes128Cfb8Dec = cfb8::Decryptor<aes::Aes128>;

#[derive(Debug)]
pub struct AsyncCryptoReader<R> {
    inner: R,
    cfb8: Option<Aes128Cfb8Dec>,
}

impl<R> AsyncCryptoReader<R> {
    pub fn new(inner: R) -> Self {
        Self {
            inner,
            cfb8: None,
        }
    }

    pub fn enable_encryption(
        &mut self,
        key: &[u8; 16],
        iv: &[u8; 16],
    ) {
        self.cfb8 = Some(Aes128Cfb8Dec::new(key.into(), iv.into()));
    }
}

impl<R: Read> Read for AsyncCryptoReader<R> {
    fn read(
        &mut self,
        buf: &mut [u8],
    ) -> Result<usize> {
        let n = self.inner.read(buf)?;
        if n != 0
            && let Some(dec) = &mut self.cfb8
        {
            for chunk in buf.chunks_mut(1) {
                let block = GenericArray::from_mut_slice(chunk);
                dec.decrypt_block_mut(block);
            }
        }
        Ok(n)
    }
}

impl<R: AsyncRead + Unpin> AsyncRead for AsyncCryptoReader<R> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<Result<()>> {
        let this = &mut *self;

        let filled_before = buf.filled().len();

        let poll = Pin::new(&mut this.inner).poll_read(cx, buf);

        match poll {
            Poll::Ready(Ok(())) => {
                let filled_after = buf.filled().len();
                let new_len = filled_after.saturating_sub(filled_before);

                if new_len > 0
                    && let Some(dec) = &mut this.cfb8
                {
                    let filled = buf.filled_mut();
                    let to_decrypt = &mut filled[filled_before..filled_after];

                    for chunk in to_decrypt.chunks_mut(1) {
                        let block = GenericArray::from_mut_slice(chunk);
                        dec.decrypt_block_mut(block);
                    }
                }

                Poll::Ready(Ok(()))
            }
            Poll::Ready(Err(e)) => Poll::Ready(Err(e)),
            Poll::Pending => Poll::Pending,
        }
    }
}
