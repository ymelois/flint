extern crate alloc;

pub mod error;

use alloc::sync::Arc;
use std::io::{
    Read as _,
    Write as _,
};
use std::net::TcpStream;

use bytebuf::ByteBufReader;
use crypto_stream::{
    CryptoReader,
    CryptoWriter,
};
use flate2::Compression as ZlibCompressionLevel;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use packet::Packet;
use parking_lot::RwLock;

use crate::error::{
    Result,
    TransportError,
};

const SEGMENT_MASK: u8 = 0b0111_1111;
const CONTINUE_MASK: u8 = 0b1000_0000;

#[derive(Debug)]
pub struct FramedStream {
    reader: Arc<RwLock<CryptoReader<TcpStream>>>,
    writer: Arc<RwLock<CryptoWriter<TcpStream>>>,
    state: Arc<RwLock<FramedConnectionState>>,
}

#[derive(Debug, Default)]
pub struct FramedConnectionState {
    pub compression_threshold: Option<usize>,
}

impl FramedStream {
    /// Creates a new framed stream from a TCP stream.
    ///
    /// # Errors
    ///
    /// This function will return an error if the TCP stream cannot be cloned.
    pub fn new(stream: TcpStream) -> Result<Self> {
        let reader = stream.try_clone()?;
        let writer = stream;

        Ok(FramedStream {
            reader: Arc::new(RwLock::new(CryptoReader::new(reader))),
            writer: Arc::new(RwLock::new(CryptoWriter::new(writer))),
            state: Arc::new(RwLock::new(FramedConnectionState::default())),
        })
    }

    pub fn enable_compression(
        &self,
        threshold: usize,
    ) {
        self.state.write().compression_threshold = Some(threshold);
    }

    pub fn disable_compression(&self) { self.state.write().compression_threshold = None; }

    pub fn enable_encryption(
        &mut self,
        key: &[u8; 16],
        iv: &[u8; 16],
    ) {
        self.reader.write().enable_encryption(key, iv);
        self.writer.write().enable_encryption(key, iv);
    }

    /// Reads a packet from the connection.
    ///
    /// # Errors
    ///
    /// Returns an error if the packet length is negative or if the packet data
    /// cannot be read.
    pub fn read_packet(&mut self) -> Result<Packet> {
        let len = self.read_varint()?;
        let len = if len < 0 {
            return Err(TransportError::NegativeLength);
        } else {
            len.cast_unsigned() as usize
        };

        let mut frame = vec![0; len];
        self.reader.write().read_exact(&mut frame)?;
        let mut frame = ByteBufReader::new(&frame);

        if self.state.read().compression_threshold.is_some() {
            let data_len = frame.read_varint()?;
            let data_len = if data_len < 0 {
                return Err(TransportError::NegativeLength);
            } else {
                data_len.cast_unsigned() as usize
            };

            if data_len != 0 {
                let mut decoder = ZlibDecoder::new(frame.as_ref());

                let mut data = vec![0; data_len];
                decoder.read_exact(&mut data)?;

                Ok(Packet::from_bytes(&data)?)
            } else {
                Ok(Packet::from_bytes(&frame)?)
            }
        } else {
            Ok(Packet::from_bytes(&frame)?)
        }
    }

    /// Writes a packet to the connection.
    ///
    /// # Errors
    ///
    /// Returns an error if the packet data cannot be written.
    pub fn write_packet(
        &mut self,
        packet: &Packet,
    ) -> Result<()> {
        let bytes = packet.to_bytes();

        if let Some(threshold) = self.state.read().compression_threshold {
            if bytes.len() >= threshold {
                let mut encoder = ZlibEncoder::new(
                    Vec::with_capacity(bytes.len()),
                    ZlibCompressionLevel::default(),
                );

                encoder.write_all(&bytes)?;

                let compressed_data = encoder.finish()?;

                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_possible_wrap,
                    reason = "Data length is lower than i32::MAX"
                )]
                let data_len = to_varint(bytes.len() as i32);

                let packet_len = data_len.len() + compressed_data.len();
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_possible_wrap,
                    reason = "Packet length is lower than i32::MAX"
                )]
                let packet_len = to_varint(packet_len as i32);

                let mut w = self.writer.write();
                w.write_all(&packet_len)?;
                w.write_all(&data_len)?;
                w.write_all(&compressed_data)?;
            } else {
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_possible_wrap,
                    reason = "Bytes length is lower than i32::MAX"
                )]
                let packet_len = to_varint(1 + bytes.len() as i32);

                let mut w = self.writer.write();
                w.write_all(&packet_len)?;
                w.write_all(&[0_u8])?;
                w.write_all(&bytes)?;
            }
        } else {
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_possible_wrap,
                reason = "Bytes length is lower than i32::MAX"
            )]
            let bytes_len = to_varint(bytes.len() as i32);

            let mut w = self.writer.write();
            w.write_all(&bytes_len)?;
            w.write_all(&bytes)?;
        }
        self.writer.write().flush()?;

        Ok(())
    }

    fn read_varint(&mut self) -> Result<i32> {
        let mut value: u32 = 0;
        let mut shift = 0;
        for _ in 0..5 {
            let mut byte = [0_u8; 1];
            self.reader.write().read_exact(&mut byte)?;
            let byte = byte[0];

            value |= u32::from(byte & SEGMENT_MASK) << shift;
            if (byte & CONTINUE_MASK) == 0 {
                return Ok(value.cast_signed());
            }
            shift += 7;
        }
        Err(TransportError::Malformed)
    }
}

impl Clone for FramedStream {
    fn clone(&self) -> Self {
        Self {
            reader: Arc::clone(&self.reader),
            writer: Arc::clone(&self.writer),
            state: Arc::clone(&self.state),
        }
    }
}

/// Converts a signed integer to a variable-length byte array.
#[must_use]
#[inline]
fn to_varint(value: i32) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(5);
    let mut value = value.cast_unsigned();
    while value > u32::from(SEGMENT_MASK) {
        #[allow(
            clippy::cast_possible_truncation,
            reason = "truncate the value to fit into a byte"
        )]
        let byte = value as u8;
        bytes.push(byte & SEGMENT_MASK | CONTINUE_MASK);
        value >>= 7;
    }
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "truncate the value to fit into a byte"
    )]
    let byte = value as u8;
    bytes.push(byte & SEGMENT_MASK);
    bytes
}
