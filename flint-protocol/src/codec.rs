//! Framing codec for Minecraft protocol packets.

use std::io::{
    Read as _,
    Write as _,
};

use bytes::{
    Buf as _,
    BufMut as _,
    Bytes,
    BytesMut,
};
use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use tokio_util::codec::{
    Decoder,
    Encoder,
};

use crate::Direction;
use crate::dec::Decode as _;
use crate::enc::Encode as _;
use crate::error::Error;
use crate::types::{
    Bounded,
    RawPacket,
    VarInt,
};

/// Maximum size of a packet frame on the wire (2 MB).
pub(crate) const MAX_PACKET_SIZE: usize = 1 << 21;

/// Maximum size of an uncompressed packet payload (8 MB).
const MAX_UNCOMPRESSED_SIZE: usize = 1 << 23;

/// Framing codec that reads and writes [`RawPacket`]s on the wire.
///
/// Handles the Minecraft packet framing format: a `VarInt` length prefix
/// followed by the packet payload. When compression is enabled, the payload
/// includes a `Data Length` `VarInt` indicating the uncompressed size (or 0
/// if the packet is below the threshold).
#[derive(Debug)]
pub struct PacketCodec {
    /// Direction this codec reads from.
    direction: Direction,
    /// Compression threshold in bytes; [`None`] means compression is disabled.
    compression_threshold: Option<VarInt>,
}

impl PacketCodec {
    /// Creates a new codec with compression disabled.
    #[must_use]
    pub fn new(direction: Direction) -> Self {
        Self {
            direction,
            compression_threshold: None,
        }
    }

    /// Enables compression with the given threshold.
    ///
    /// Packets whose uncompressed size is below the threshold are sent
    /// uncompressed with a `Data Length` of 0. Packets at or above the
    /// threshold are zlib-compressed.
    pub fn set_compression_threshold(
        &mut self,
        compression_threshold: VarInt,
    ) {
        self.compression_threshold = Some(compression_threshold);
    }
}

impl Decoder for PacketCodec {
    type Item = RawPacket;
    type Error = Error;

    fn decode(
        &mut self,
        src: &mut BytesMut,
    ) -> Result<Option<Self::Item>, Self::Error> {
        let mut data = match Bounded::<Bytes, MAX_PACKET_SIZE>::decode(src) {
            Ok(data) => data,
            Err(Error::Incomplete {
                requested,
                available,
            }) => {
                src.reserve(requested.saturating_sub(available));
                return Ok(None);
            }
            Err(err) => return Err(err),
        };

        if self.compression_threshold.is_none() {
            return Ok(Some(RawPacket {
                id: VarInt::decode(&mut data)?,
                data: data.split_off(0),
            }));
        }

        // Serverbound packets enforce a maximum uncompressed size bound.
        let decompressed_len = if self.direction == Direction::Serverbound {
            Bounded::<VarInt, MAX_UNCOMPRESSED_SIZE>::decode(&mut data)?.0
        } else {
            VarInt::decode(&mut data)?
        };

        if decompressed_len.0 > 0 {
            let mut decoder = ZlibDecoder::new(data.reader());
            let mut decompressed = Vec::with_capacity(decompressed_len.0 as usize);
            decoder.read_to_end(&mut decompressed)?;

            let mut data = Bytes::from(decompressed);

            Ok(Some(RawPacket {
                id: VarInt::decode(&mut data)?,
                data: data.split_off(0),
            }))
        } else {
            Ok(Some(RawPacket {
                id: VarInt::decode(&mut data)?,
                data: data.split_off(0),
            }))
        }
    }
}

impl Encoder<RawPacket> for PacketCodec {
    type Error = Error;

    fn encode(
        &mut self,
        item: RawPacket,
        dst: &mut BytesMut,
    ) -> Result<(), Self::Error> {
        let id_size = item.id.size() as usize;
        let data_len = item.data.len();

        let packet_size = id_size.saturating_add(data_len);

        let Some(compression_threshold) = self.compression_threshold else {
            // No compression: [Packet Length] [Packet ID] [Data]
            if packet_size > MAX_PACKET_SIZE {
                return Err(Error::BoundingExceeded {
                    max: MAX_PACKET_SIZE,
                    value: packet_size,
                });
            }

            #[allow(clippy::cast_possible_truncation, reason = "checked above")]
            let packet_size_varint = VarInt::from(packet_size as u32);

            packet_size_varint.encode(dst)?;
            item.id.encode(dst)?;
            dst.put(item.data);
            return Ok(());
        };

        if packet_size >= compression_threshold {
            if packet_size > MAX_UNCOMPRESSED_SIZE {
                return Err(Error::BoundingExceeded {
                    max: MAX_UNCOMPRESSED_SIZE,
                    value: packet_size,
                });
            }

            // Data Length = uncompressed size of (Packet ID + Data)
            #[allow(clippy::cast_possible_truncation, reason = "checked above")]
            let data_length = VarInt::from(packet_size as u32);

            // Put Packet ID + Data into a temporary buffer
            let mut uncompressed = BytesMut::with_capacity(packet_size);
            item.id.encode(&mut uncompressed)?;
            uncompressed.put(item.data);

            // Compress the buffer
            let compressed_buf = BytesMut::with_capacity(packet_size / 4);
            let mut encoder = ZlibEncoder::new(compressed_buf.writer(), Compression::default());
            encoder.write_all(uncompressed.chunk())?;
            let compressed_buf = encoder.finish()?.into_inner().freeze();

            // Packet Length = size of (Data Length VarInt + Compressed Data)
            let packet_length = (data_length.size() as usize).saturating_add(compressed_buf.len());
            if packet_length > MAX_PACKET_SIZE {
                return Err(Error::BoundingExceeded {
                    max: MAX_PACKET_SIZE,
                    value: packet_length,
                });
            }

            #[allow(clippy::cast_possible_truncation, reason = "checked above")]
            let packet_length_varint = VarInt(packet_length as u32);

            packet_length_varint.encode(dst)?;
            data_length.encode(dst)?;
            dst.put(compressed_buf);
        } else {
            // Below threshold: [Packet Length] [Data Length = 0] [Packet ID] [Data]
            let frame_size = packet_size.saturating_add(1); // +1 for the 0x00 byte
            if frame_size > MAX_PACKET_SIZE {
                return Err(Error::BoundingExceeded {
                    max: MAX_PACKET_SIZE,
                    value: frame_size,
                });
            }

            #[allow(clippy::cast_possible_truncation, reason = "checked above")]
            let packet_size_varint = VarInt::from(frame_size as u32);

            packet_size_varint.encode(dst)?;
            0_u8.encode(dst)?; // Data Length = 0 (not compressed)
            item.id.encode(dst)?;
            dst.put(item.data);
        }

        Ok(())
    }
}
