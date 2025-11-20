use std::io::{
    Error,
    ErrorKind,
    Result,
};

use tokio::io::{
    AsyncRead,
    AsyncReadExt as _,
};

use super::{
    CONTINUE_MASK,
    SEGMENT_MASK,
};

pub trait AsyncReadVarint: AsyncRead + Unpin {
    fn read_varint(&mut self) -> impl Future<Output = Result<(i32, usize)>> {
        async {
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
    }

    fn read_len(&mut self) -> impl Future<Output = Result<(usize, usize)>> {
        async {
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
}

impl<R: AsyncRead + Unpin> AsyncReadVarint for R {}
