use tokio::io::{
    AsyncRead,
    AsyncWrite,
};

use super::{
    PacketReader,
    PacketWriter,
};
use crate::error::Result;
use crate::packet::Packet;

pub struct PacketChannel<R, W> {
    pub reader: PacketReader<R>,
    pub writer: PacketWriter<W>,
}

impl<R, W> PacketChannel<R, W> {
    pub fn new(
        reader: R,
        writer: W,
    ) -> Self {
        Self {
            reader: PacketReader::new(reader),
            writer: PacketWriter::new(writer),
        }
    }

    pub fn set_compression(
        &mut self,
        threshold: usize,
    ) {
        self.reader.enable_compression();
        self.writer.set_compression(threshold);
    }

    pub fn unset_compression(&mut self) {
        self.reader.disable_compression();
        self.writer.unset_compression();
    }
}

impl<R, W> PacketChannel<R, W>
where
    R: AsyncRead + Unpin,
{
    pub async fn read_packet(&mut self) -> Result<(Packet<'static>, usize)> {
        self.reader.read_packet().await
    }
}

impl<R, W> PacketChannel<R, W>
where
    W: AsyncWrite + Unpin,
{
    pub async fn write_packet<'packet_ref, P: AsRef<Packet<'packet_ref>>>(
        &mut self,
        packet: P,
    ) -> Result<usize> {
        self.writer.write_packet(packet).await
    }
}
