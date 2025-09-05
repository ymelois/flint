use std::io;

use cipher::generic_array::GenericArray;
use cipher::{
    BlockEncryptMut as _,
    KeyIvInit as _,
};

type Aes128Cfb8Enc = cfb8::Encryptor<aes::Aes128>;

#[derive(Debug)]
pub struct CryptoWriter<W: io::Write> {
    inner: W,
    cfb8: Option<Aes128Cfb8Enc>,
}

impl<W: io::Write> CryptoWriter<W> {
    pub fn new(inner: W) -> Self {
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
        self.cfb8 = Some(Aes128Cfb8Enc::new(key.into(), iv.into()));
    }
}

impl<W: io::Write> io::Write for CryptoWriter<W> {
    fn write(
        &mut self,
        buf: &[u8],
    ) -> io::Result<usize> {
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

    fn flush(&mut self) -> io::Result<()> { self.inner.flush() }
}
