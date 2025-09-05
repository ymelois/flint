use std::io;

use cipher::generic_array::GenericArray;
use cipher::{
    BlockDecryptMut as _,
    KeyIvInit as _,
};

type Aes128Cfb8Dec = cfb8::Decryptor<aes::Aes128>;

#[derive(Debug)]
pub struct CryptoReader<R: io::Read> {
    inner: R,
    cfb8: Option<Aes128Cfb8Dec>,
}

impl<R: io::Read> CryptoReader<R> {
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

impl<R: io::Read> io::Read for CryptoReader<R> {
    fn read(
        &mut self,
        buf: &mut [u8],
    ) -> io::Result<usize> {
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
