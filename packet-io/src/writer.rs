use std::io::{
    Cursor,
    Result,
};

use async_compression::tokio::write::ZlibEncoder;
use frame_io::{
    Frame,
    FrameWriter,
};
use io_ext::AsyncWriteExt as _;
use tokio::io::{
    AsyncWrite,
    AsyncWriteExt as _,
};

use super::Packet;

#[derive(Debug)]
pub struct PacketWriter<W> {
    frame_writer: FrameWriter<W>,
    compression_threshold: Option<usize>,
}

impl<W> PacketWriter<W> {
    pub fn new(inner: W) -> Self {
        Self {
            frame_writer: FrameWriter::new(inner),
            compression_threshold: None,
        }
    }

    pub fn set_compression(
        &mut self,
        threshold: usize,
    ) {
        self.compression_threshold = Some(threshold);
    }

    pub fn unset_compression(&mut self) { self.compression_threshold = None; }

    pub fn get_ref(&mut self) -> &W { self.frame_writer.get_ref() }

    pub fn get_mut(&mut self) -> &mut W { self.frame_writer.get_mut() }
}

impl<W: AsyncWrite + Unpin> PacketWriter<W> {
    pub async fn write_packet<'packet_ref, P: AsRef<Packet<'packet_ref>>>(
        &mut self,
        packet: P,
    ) -> Result<usize> {
        let packet = packet.as_ref();

        if packet.is_legacy() {
            let data = packet.data();
            let frame = Frame::LegacyRef {
                data,
            };
            return self.frame_writer.write_frame(frame).await;
        }

        let mut data = Cursor::new(Vec::new());
        data.write_varint(packet.id()).await?;
        data.write_all(packet.data()).await?;
        data.flush().await?;
        let data = data.into_inner();

        let frame_data = if let Some(compression_threshold) = self.compression_threshold {
            let mut frame_data = Cursor::new(Vec::new());

            if data.len() >= compression_threshold {
                frame_data.write_len(data.len()).await?;

                let mut encoder = ZlibEncoder::new(&mut frame_data);
                encoder.write_all(&data).await?;
                encoder.flush().await?;
            } else {
                frame_data.write_len(0).await?;
                frame_data.write_all(&data).await?;
                frame_data.flush().await?;
            }

            &frame_data.into_inner()
        } else {
            &data
        };

        self.frame_writer
            .write_frame(Frame::new_ref(frame_data))
            .await
    }
}
