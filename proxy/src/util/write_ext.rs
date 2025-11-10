use std::io;

const SEGMENT_MASK: u8 = 0b0111_1111;
const CONTINUE_MASK: u8 = 0b1000_0000;

pub trait WriteExt: io::Write {
    fn write_varint(
        &mut self,
        mut value: i32,
    ) -> io::Result<usize> {
        let mut bytes_written = 0;
        while value > i32::from(SEGMENT_MASK) {
            let byte = (value.cast_unsigned() & 0xFF) as u8;
            self.write_all(&[byte & SEGMENT_MASK | CONTINUE_MASK])?;
            value >>= 7;
            bytes_written += 1;
        }
        let byte = (value.cast_unsigned() & 0xFF) as u8;
        self.write_all(&[byte & SEGMENT_MASK])?;
        Ok(bytes_written + 1)
    }

    fn write_len(
        &mut self,
        value: usize,
    ) -> io::Result<usize> {
        #[allow(
            clippy::cast_possible_truncation,
            reason = "len should never exceed i32::MAX elems"
        )]
        self.write_varint(value.cast_signed() as i32)
    }
}

impl<W: io::Write> WriteExt for W {}
