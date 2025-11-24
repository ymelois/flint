use std::io::Result;

use tokio::io::{
    AsyncWrite,
    AsyncWriteExt as _,
};

use super::{
    CONTINUE_MASK,
    SEGMENT_MASK,
};

pub trait AsyncWriteExt: AsyncWrite + Unpin {
    fn write_varint(
        &mut self,
        mut value: i32,
    ) -> impl Future<Output = Result<usize>> {
        async move {
            let mut bytes_written = 0;
            while value > i32::from(SEGMENT_MASK) {
                let byte = (value.cast_unsigned() & 0xFF) as u8;
                self.write_all(&[byte & SEGMENT_MASK | CONTINUE_MASK])
                    .await?;
                value >>= 7;
                bytes_written += 1;
            }
            let byte = (value.cast_unsigned() & 0xFF) as u8;
            self.write_all(&[byte & SEGMENT_MASK]).await?;
            Ok(bytes_written + 1)
        }
    }

    fn write_len(
        &mut self,
        value: usize,
    ) -> impl Future<Output = Result<usize>> {
        async move {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "len should never exceed i32::MAX elems"
            )]
            self.write_varint(value.cast_signed() as i32).await
        }
    }
}

impl<W: AsyncWrite + Unpin> AsyncWriteExt for W {}
