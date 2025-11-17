use std::io::Cursor;

use async_compression::tokio::bufread::ZlibDecoder;
use tokio::io::{
    AsyncRead,
    AsyncReadExt as _,
};

use crate::error::Result;
use crate::frame::FrameReader;
use crate::packet::Packet;
use crate::util::AsyncReadVarint as _;

pub struct PacketReader<R> {
    frame_reader: FrameReader<R>,
    has_compression: bool,
}

impl<R> PacketReader<R> {
    pub fn new(inner: R) -> Self {
        Self {
            frame_reader: FrameReader::new(inner),
            has_compression: false,
        }
    }

    pub fn enable_compression(&mut self) { self.has_compression = true; }

    pub fn disable_compression(&mut self) { self.has_compression = false; }

    pub fn get_ref(&mut self) -> &R { self.frame_reader.get_ref() }

    pub fn get_mut(&mut self) -> &mut R { self.frame_reader.get_mut() }
}

impl<R: AsyncRead + Unpin> PacketReader<R> {
    pub async fn read_packet(&mut self) -> Result<(Packet<'static>, usize)> {
        let (frame, read_bytes) = self.frame_reader.read_frame().await?;
        let frame_len = frame.data().len();

        let mut frame = Cursor::new(frame.data());

        let packet = if self.has_compression {
            let (data_len, read) = frame.read_len().await?;

            if data_len != 0 {
                let mut decoder = ZlibDecoder::new(frame);

                let (packet_id, read) = decoder.read_varint().await?;

                let mut packet_data = vec![0; data_len - read];
                decoder.read_exact(&mut packet_data).await?;

                Packet::new_owned(packet_id, packet_data)
            } else {
                let (packet_id, read_) = frame.read_varint().await?;

                let mut packet_data = vec![0; frame_len - read - read_];
                frame.read_exact(&mut packet_data).await?;

                Packet::new_owned(packet_id, packet_data)
            }
        } else {
            let (packet_id, read) = frame.read_varint().await?;

            let mut packet_data = vec![0; frame_len - read];
            frame.read_exact(&mut packet_data).await?;

            Packet::new_owned(packet_id, packet_data)
        };

        Ok((packet, read_bytes))
    }
}
