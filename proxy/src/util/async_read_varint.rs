use std::io::{
    Error,
    ErrorKind,
    Result,
};

use tokio::io::{
    AsyncRead,
    AsyncReadExt as _,
};

const SEGMENT_MASK: u8 = 0b0111_1111;
const CONTINUE_MASK: u8 = 0b1000_0000;

pub trait AsyncReadVarint: AsyncRead + Unpin {
    async fn read_varint(&mut self) -> Result<(i32, usize)> {
        let mut value = 0;
        let mut shift = 0;
        for i in 0..5 {
            let mut buf = [0_u8; 1];
            self.read_exact(&mut buf).await?;
            let byte = buf[0];

            value |= i32::from(byte & SEGMENT_MASK) << shift;
            if (byte & CONTINUE_MASK) == 0 {
                return Ok((value, i + 1));
            }
            shift += 7;
        }
        Err(Error::new(ErrorKind::InvalidData, "VarInt too long"))
    }

    async fn read_len(&mut self) -> Result<(usize, usize)> {
        let (value, read) = self.read_varint().await?;
        if value < 0 {
            Err(Error::new(
                ErrorKind::InvalidData,
                "Length cannot be negative",
            ))
        } else {
            Ok((value.cast_unsigned() as usize, read))
        }
    }
}

impl<R: AsyncRead + Unpin> AsyncReadVarint for R {}
