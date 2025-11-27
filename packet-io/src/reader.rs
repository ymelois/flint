use std::io::{
    Cursor,
    Result,
};

use async_compression::tokio::bufread::ZlibDecoder;
use frame_io::FrameReader;
use io_ext::{
    AsyncPeek,
    AsyncReadExt as _,
};
use tokio::io::{
    AsyncRead,
    AsyncReadExt as _,
};

use super::Packet;

#[derive(Debug)]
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

    pub fn maybe_legacy(
        &mut self,
        maybe_legacy: bool,
    ) {
        self.frame_reader.maybe_legacy(maybe_legacy);
    }
}

impl<R: AsyncRead + AsyncPeek + Unpin> PacketReader<R> {
    pub async fn read_packet(&mut self) -> Result<(Packet<'static>, usize)> {
        let (frame, read_bytes) = self.frame_reader.read_frame().await?;

        if frame.is_legacy() {
            let data = frame.data().to_vec();
            let data_len = data.len();
            let packet = Packet::LegacyOwned {
                data,
            };
            return Ok((packet, data_len));
        }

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
