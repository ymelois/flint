use std::io::{
    self,
    Read as _,
};

use flate2::read::ZlibDecoder;

use crate::frame::FrameReader;
use crate::packet::Packet;
use crate::util::ReadExt as _;

pub struct PacketReader<R: io::Read> {
    frame_reader: FrameReader<R>,
    has_compression: bool,
}

impl<R: io::Read> PacketReader<R> {
    pub fn new(inner: R) -> Self {
        Self {
            frame_reader: FrameReader::new(inner),
            has_compression: false,
        }
    }

    pub fn read_packet(&mut self) -> io::Result<(Packet<'static>, usize)> {
        let (frame, read_bytes) = self.frame_reader.read_frame()?;
        let frame_len = frame.data().len();

        let mut frame = io::Cursor::new(frame.data());

        let packet = if self.has_compression {
            let (data_len, read) = frame.read_len()?;

            if data_len != 0 {
                let mut decoder = ZlibDecoder::new(frame);

                let (packet_id, read) = decoder.read_varint()?;

                let mut packet_data = vec![0; data_len - read];
                decoder.read_exact(&mut packet_data)?;

                Packet::new_owned(packet_id, packet_data)
            } else {
                let (packet_id, read_) = frame.read_varint()?;

                let mut packet_data = vec![0; frame_len - read - read_];
                frame.read_exact(&mut packet_data)?;

                Packet::new_owned(packet_id, packet_data)
            }
        } else {
            let (packet_id, read) = frame.read_varint()?;

            let mut packet_data = vec![0; frame_len - read];
            frame.read_exact(&mut packet_data)?;

            Packet::new_owned(packet_id, packet_data)
        };

        Ok((packet, read_bytes))
    }
}
