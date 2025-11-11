use std::io::{
    self,
    Write as _,
};

use flate2::Compression;
use flate2::write::ZlibEncoder;

use crate::frame::{
    Frame,
    FrameWriter,
};
use crate::packet::Packet;
use crate::util::WriteExt as _;

pub struct PacketWriter<W: io::Write> {
    frame_writer: FrameWriter<W>,
    compression_threshold: Option<usize>,
}

impl<W: io::Write> PacketWriter<W> {
    pub fn new(inner: W) -> Self {
        Self {
            frame_writer: FrameWriter::new(inner),
            compression_threshold: None,
        }
    }

    pub fn write_packet<'packet_ref, P: AsRef<Packet<'packet_ref>>>(
        &mut self,
        packet: P,
    ) -> io::Result<usize> {
        let packet = packet.as_ref();

        let mut data = io::Cursor::new(Vec::new());
        data.write_varint(packet.id())?;
        data.write_all(packet.data())?;
        let data = data.into_inner();

        let frame_data = if let Some(compression_threshold) = self.compression_threshold {
            let mut frame_data = io::Cursor::new(Vec::new());

            if data.len() >= compression_threshold {
                frame_data.write_len(data.len())?;

                let mut encoder = ZlibEncoder::new(&mut frame_data, Compression::default());
                encoder.write_all(&data)?;
                encoder.finish()?;
            } else {
                frame_data.write_len(0)?;
                frame_data.write_all(&data)?;
            }

            &frame_data.into_inner()
        } else {
            &data
        };

        self.frame_writer.write_frame(Frame::new_ref(frame_data))
    }
}
