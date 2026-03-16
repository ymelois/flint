//! Clientbound Login Compression packet.
//!
//! Sent by the server during the login phase to enable packet compression.
//! All subsequent packets (in both directions) use the compressed format.

use bytes::{
    Buf,
    BufMut,
};

use crate::dec::Decode;
use crate::enc::Encode;
use crate::error::Error;
use crate::types::VarInt;

/// Clientbound packet that enables compression on the connection.
///
/// Packets whose uncompressed size is below the threshold are sent with
/// `Data Length = 0` (uncompressed). Packets at or above the threshold
/// are zlib-compressed.
#[derive(Debug)]
pub struct LoginCompression {
    /// Minimum packet size in bytes before compression is applied.
    pub compression_threshold: VarInt,
}

impl Decode for LoginCompression {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        Ok(Self {
            compression_threshold: VarInt::decode(src)?,
        })
    }
}

impl Encode for LoginCompression {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        self.compression_threshold.encode(dst)?;
        Ok(())
    }
}
