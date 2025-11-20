mod async_read_varint;
mod async_write_varint;

pub use async_read_varint::AsyncReadVarint;
pub use async_write_varint::AsyncWriteVarint;

const SEGMENT_MASK: u8 = 0b0111_1111;
const CONTINUE_MASK: u8 = 0b1000_0000;
