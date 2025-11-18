use std::io::Result;

use tokio::io::AsyncWriteExt;

const SEGMENT_MASK: u8 = 0b0111_1111;
const CONTINUE_MASK: u8 = 0b1000_0000;

pub trait AsyncWriteVarint: AsyncWriteExt + Unpin {
    async fn write_varint(
        &mut self,
        mut value: i32,
    ) -> Result<usize> {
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

    async fn write_len(
        &mut self,
        value: usize,
    ) -> Result<usize> {
        #[allow(
            clippy::cast_possible_truncation,
            reason = "len should never exceed i32::MAX elems"
        )]
        self.write_varint(value.cast_signed() as i32).await
    }
}

impl<W: AsyncWriteExt + Unpin> AsyncWriteVarint for W {}
