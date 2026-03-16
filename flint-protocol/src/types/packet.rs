//! Protocol packet types.

use std::ops::{
    Deref,
    DerefMut,
};

use bytes::{
    Buf,
    BufMut,
    Bytes,
    BytesMut,
};

use crate::codec::MAX_PACKET_SIZE;
use crate::dec::Decode;
use crate::enc::Encode;
use crate::error::Error;
use crate::types::{
    Bounded,
    PeekBuf,
    VarInt,
};

/// A length-prefixed packet with an uninterpreted payload, bounded to 2 MB.
#[derive(Debug)]
pub struct RawPacket {
    /// Packet type identifier.
    pub(crate) id: VarInt,
    /// Packet payload bytes following the ID.
    pub(crate) data: Bytes,
}

impl RawPacket {
    /// Returns the packet type identifier.
    pub fn id(&self) -> u32 { self.id.0 }

    /// Returns the packet payload bytes following the ID.
    pub fn data(&self) -> &[u8] { self.data.chunk() }
}

impl Decode for RawPacket {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        let mut data = Bounded::<Bytes, MAX_PACKET_SIZE>::decode(src)?;

        let id = VarInt::decode(&mut data)?;
        let data = data.split_off(0);

        Ok(RawPacket {
            id,
            data,
        })
    }
}

impl Encode for RawPacket {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        let id_size = self.id.size() as usize;
        let data_len = self.data.len();

        let packet_len = id_size.saturating_add(data_len);

        if packet_len > MAX_PACKET_SIZE {
            return Err(Error::BoundingExceeded {
                max: MAX_PACKET_SIZE,
                value: packet_len,
            });
        }

        #[allow(clippy::cast_possible_truncation, reason = "checked above")]
        let varint = VarInt::from(packet_len as u32);

        varint.encode(dst)?;
        self.id.encode(dst)?;
        dst.put(self.data);
        Ok(())
    }
}

/// A typed wrapper around [`RawPacket`] with copy-on-write semantics.
///
/// Mutating through [`DerefMut`] marks the packet dirty so that
/// [`into_raw`](Packet::into_raw) re-encodes from the parsed value.
/// Unmodified packets return the original wire bytes as-is.
pub struct Packet<P> {
    /// Original wire representation.
    raw: RawPacket,
    /// Parsed payload.
    parsed: P,
    /// Whether the parsed payload has been mutated since decoding.
    dirty: bool,
}

impl<P> Packet<P> {
    /// Creates a new dirty packet that will be encoded on
    /// [`into_raw`](Packet::into_raw).
    pub fn new(
        id: u32,
        packet: P,
    ) -> Self {
        Self {
            raw: RawPacket {
                id: VarInt(id),
                data: Bytes::new(),
            },
            parsed: packet,
            dirty: true,
        }
    }

    /// Returns the packet ID.
    pub fn id(&self) -> u32 { self.raw.id.0 }

    /// Consumes the wrapper and returns the parsed payload.
    pub fn into_inner(self) -> P { self.parsed }
}

impl<P: Decode> Packet<P> {
    /// Eagerly decodes a [`RawPacket`] into a typed packet.
    ///
    /// # Errors
    ///
    /// Returns an error if the raw data cannot be decoded as `P`.
    pub fn from_raw(raw: RawPacket) -> Result<Self, Error> {
        let mut peek = PeekBuf::new(&raw.data);

        let parsed = P::decode(&mut peek)?;

        Ok(Self {
            raw,
            parsed,
            dirty: false,
        })
    }
}

impl<P: Encode> Packet<P> {
    /// Converts back into a [`RawPacket`], re-encoding only if dirty.
    ///
    /// # Errors
    ///
    /// Returns an error if encoding the payload fails.
    pub fn into_raw(mut self) -> Result<RawPacket, Error> {
        if self.dirty {
            let mut buf = BytesMut::new();
            self.parsed.encode(&mut buf)?;
            self.raw.data = buf.freeze();
            Ok(self.raw)
        } else {
            Ok(self.raw)
        }
    }
}

impl<P> Deref for Packet<P> {
    type Target = P;

    fn deref(&self) -> &Self::Target { &self.parsed }
}

impl<P> DerefMut for Packet<P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dirty = true;
        &mut self.parsed
    }
}
