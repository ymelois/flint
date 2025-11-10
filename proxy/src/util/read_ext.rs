use std::io;

const SEGMENT_MASK: u8 = 0b0111_1111;
const CONTINUE_MASK: u8 = 0b1000_0000;

pub trait ReadExt: io::Read {
    fn read_varint(&mut self) -> io::Result<(i32, usize)> {
        let mut value = 0;
        let mut shift = 0;
        for i in 0..5 {
            let mut buf = [0_u8; 1];
            self.read_exact(&mut buf)?;
            let byte = buf[0];

            value |= i32::from(byte & SEGMENT_MASK) << shift;
            if (byte & CONTINUE_MASK) == 0 {
                return Ok((value, i + 1));
            }
            shift += 7;
        }
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "VarInt too long",
        ))
    }

    fn read_len(&mut self) -> io::Result<(usize, usize)> {
        let (value, read) = self.read_varint()?;
        if value < 0 {
            Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Length cannot be negative",
            ))
        } else {
            Ok((value.cast_unsigned() as usize, read))
        }
    }
}

impl<R: io::Read> ReadExt for R {}
