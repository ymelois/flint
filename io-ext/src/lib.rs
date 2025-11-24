mod async_peek;
mod async_read_ext;
mod async_write_ext;

pub use async_peek::AsyncPeek;
pub use async_read_ext::AsyncReadExt;
pub use async_write_ext::AsyncWriteExt;

const SEGMENT_MASK: u8 = 0b0111_1111;
const CONTINUE_MASK: u8 = 0b1000_0000;
