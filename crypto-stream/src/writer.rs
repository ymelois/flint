use std::io::{
    Result,
    Write,
};
use std::pin::Pin;
use std::task::{
    Context,
    Poll,
};

use cipher::generic_array::GenericArray;
use cipher::{
    BlockEncryptMut as _,
    KeyIvInit as _,
};
use tokio::io::AsyncWrite;

type Aes128Cfb8Enc = cfb8::Encryptor<aes::Aes128>;

#[derive(Debug)]
pub struct AsyncCryptoWriter<W> {
    inner: W,
    cfb8: Option<Aes128Cfb8Enc>,
    pending: Vec<u8>,
}

impl<W> AsyncCryptoWriter<W> {
    pub fn new(inner: W) -> Self {
        Self {
            inner,
            cfb8: None,
            pending: Vec::new(),
        }
    }

    pub fn enable_encryption(
        &mut self,
        key: &[u8; 16],
        iv: &[u8; 16],
    ) {
        self.cfb8 = Some(Aes128Cfb8Enc::new(key.into(), iv.into()));
    }
}

impl<W: Write> Write for AsyncCryptoWriter<W> {
    fn write(
        &mut self,
        buf: &[u8],
    ) -> Result<usize> {
        if let Some(enc) = &mut self.cfb8 {
            let mut tmp = vec![0_u8; buf.len()];

            for i in 0..buf.len() {
                let in_block = GenericArray::from_slice(&buf[i..=i]);
                let out_block = GenericArray::from_mut_slice(&mut tmp[i..=i]);

                enc.encrypt_block_b2b_mut(in_block, out_block);
            }

            self.inner.write_all(&tmp)?;
            Ok(tmp.len())
        } else {
            self.inner.write(buf)
        }
    }

    fn flush(&mut self) -> Result<()> { self.inner.flush() }
}

impl<W: AsyncWrite + Unpin> AsyncWrite for AsyncCryptoWriter<W> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<Result<usize>> {
        let this = &mut *self;

        if let Some(enc) = &mut this.cfb8 {
            if !buf.is_empty() {
                let start = this.pending.len();
                this.pending.resize(start + buf.len(), 0);

                for i in 0..buf.len() {
                    let in_block = GenericArray::from_slice(&buf[i..=i]);
                    let out_block =
                        GenericArray::from_mut_slice(&mut this.pending[start + i..=start + i]);

                    enc.encrypt_block_b2b_mut(in_block, out_block);
                }
            }

            Poll::Ready(Ok(buf.len()))
        } else {
            Pin::new(&mut this.inner).poll_write(cx, buf)
        }
    }

    fn poll_flush(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Result<()>> {
        let this = &mut *self;

        while !this.pending.is_empty() {
            match Pin::new(&mut this.inner).poll_write(cx, &this.pending) {
                Poll::Ready(Err(e)) => return Poll::Ready(Err(e)),
                Poll::Ready(Ok(0)) | Poll::Pending => return Poll::Pending,
                Poll::Ready(Ok(n)) => {
                    this.pending.drain(..n);
                }
            }
        }

        Pin::new(&mut this.inner).poll_flush(cx)
    }

    fn poll_shutdown(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Result<()>> {
        match self.as_mut().poll_flush(cx) {
            Poll::Ready(Ok(())) => {
                let this = &mut *self;
                Pin::new(&mut this.inner).poll_shutdown(cx)
            }
            Poll::Ready(Err(e)) => Poll::Ready(Err(e)),
            Poll::Pending => Poll::Pending,
        }
    }
}
