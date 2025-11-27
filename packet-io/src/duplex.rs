use std::io::Result;

use io_ext::AsyncPeek;
use tokio::io::{
    AsyncRead,
    AsyncWrite,
};

use super::{
    Packet,
    PacketReader,
    PacketWriter,
};

#[derive(Debug)]
pub struct PacketDuplex<R, W> {
    pub reader: PacketReader<R>,
    pub writer: PacketWriter<W>,
}

impl<R, W> PacketDuplex<R, W> {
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

    pub fn maybe_legacy(
        &mut self,
        maybe_legacy: bool,
    ) {
        self.reader.maybe_legacy(maybe_legacy);
    }
}

impl<R, W> PacketDuplex<R, W>
where
    R: AsyncRead + AsyncPeek + Unpin,
{
    pub async fn read_packet(&mut self) -> Result<(Packet<'static>, usize)> {
        self.reader.read_packet().await
    }
}

impl<R, W> PacketDuplex<R, W>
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
