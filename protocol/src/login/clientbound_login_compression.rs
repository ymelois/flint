use alloc::vec::Vec;

use bytebuf::{
    ByteBufReader,
    ByteBufWriter,
};
use packet::Packet;
use packet::error::PacketError;

#[derive(Debug)]
pub struct ClientboundLoginCompression {
    pub size: i32,
}

impl ClientboundLoginCompression {
    const ID: i32 = 0x03;
}

impl TryFrom<&Packet> for ClientboundLoginCompression {
    type Error = PacketError;

    fn try_from(value: &Packet) -> Result<Self, Self::Error> {
        if value.id != Self::ID {
            return Err(PacketError::InvalidId(value.id));
        }

        let mut reader = ByteBufReader::new(&value.data);

        Ok(Self {
            size: reader.read_varint()?,
        })
    }
}

impl From<&ClientboundLoginCompression> for Packet {
    fn from(value: &ClientboundLoginCompression) -> Self {
        let buf = Vec::new();
        let mut writer = ByteBufWriter::new(buf);

        writer.write_varint(value.size);

        Self {
            id: ClientboundLoginCompression::ID,
            data: writer.into_inner(),
        }
    }
}
