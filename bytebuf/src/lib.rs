#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "alloc")]
extern crate alloc;

pub mod error;
pub mod reader;
#[cfg(feature = "alloc")]
pub mod writer;

pub use error::BufError;
pub use reader::ByteBufReader;
#[cfg(feature = "alloc")]
pub use writer::ByteBufWriter;

const SEGMENT_MASK: u8 = 0b0111_1111;
const CONTINUE_MASK: u8 = 0b1000_0000;
