//! Protocol types.

mod varint;

pub use varint::{
    Error as VarIntError,
    VarInt,
};

/// Protocol data frame.
#[derive(Debug)]
pub struct Frame {
    /// Frame length.
    pub(crate) varint: VarInt,
    /// Frame data.
    pub data: Vec<u8>,
}
