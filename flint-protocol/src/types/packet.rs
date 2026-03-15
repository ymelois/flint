//! Protocol packet.

use bytes::{
    Buf,
    Bytes,
};

use crate::dec::{
    Decode,
    Error as DecodeError,
};
use crate::enc::Encode;
use crate::types::{
    Bounded,
    VarInt,
};

/// A length-prefixed packet with an uninterpreted payload.
///
/// The payload size is bounded to 2 MB (`1 << 21` bytes), the maximum
/// packet size imposed by the Minecraft protocol.
/// Decoding rejects packets that exceed this limit; encoding panics.
#[derive(Debug)]
pub struct RawPacket {
    /// Packet type identifier.
    id: VarInt,
    /// Packet payload after the id.
    data: Bytes,
}

impl Decode<'_> for RawPacket {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, DecodeError> {
        let mut data = Bounded::<Bytes, { 1 << 21 }>::decode(src)?;

        let id = VarInt::decode(&mut data)?;
        let data = data.split_off(0);

        Ok(RawPacket {
            id,
            data,
        })
    }
}

impl Encode for RawPacket {
    fn encode<B: bytes::BufMut>(
        self,
        dst: &mut B,
    ) {
        let id_size = self.id.size() as usize;
        let data_len = self.data.len();

        let packet_len = id_size.saturating_add(data_len);

        assert!(packet_len < 1 << 21, "packet length exceeds 2 MB");

        #[allow(clippy::cast_possible_truncation, reason = "asserted above")]
        let varint = VarInt(packet_len as u32);

        varint.encode(dst);
        self.id.encode(dst);
        dst.put(self.data);
    }
}
