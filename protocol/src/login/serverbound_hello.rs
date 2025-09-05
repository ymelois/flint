use alloc::string::String;
use alloc::vec::Vec;

use bytebuf::{
    ByteBufReader,
    ByteBufWriter,
};
use packet::Packet;
use packet::error::PacketError;

use crate::types::Uuid;

#[derive(Debug)]
pub struct ServerboundHello {
    pub name: String,
    pub uuid: Uuid,
}

impl ServerboundHello {
    const ID: i32 = 0x00;
}

impl TryFrom<&Packet> for ServerboundHello {
    type Error = PacketError;

    fn try_from(value: &Packet) -> Result<Self, Self::Error> {
        if value.id != Self::ID {
            return Err(PacketError::InvalidId(value.id));
        }

        let mut reader = ByteBufReader::new(&value.data);

        Ok(Self {
            name: reader.read()?,
            uuid: reader.read()?,
        })
    }
}

impl From<&ServerboundHello> for Packet {
    fn from(value: &ServerboundHello) -> Self {
        let buf = Vec::new();
        let mut writer = ByteBufWriter::new(buf);

        writer.write(&value.name);
        writer.write(value.uuid);

        Self {
            id: ServerboundHello::ID,
            data: writer.into_inner(),
        }
    }
}
