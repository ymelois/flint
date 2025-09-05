#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod error;

use alloc::vec::Vec;

use bytebuf::{
    BufError,
    ByteBufReader,
    ByteBufWriter,
};

#[derive(Debug)]
pub struct Packet {
    pub id: i32,
    pub data: Vec<u8>,
}

impl Packet {
    /// Creates a new packet from a byte slice.
    ///
    /// # Errors
    ///
    /// Returns a `BufError` if the byte slice is not a valid packet.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, BufError> {
        let mut reader = ByteBufReader::new(bytes);
        Ok(Packet {
            id: reader.read_varint()?,
            data: reader.to_vec(),
        })
    }

    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut writer = ByteBufWriter::new(Vec::new());
        writer.write_varint(self.id);
        writer.write_bytes(&self.data);
        writer.into_inner()
    }
}
