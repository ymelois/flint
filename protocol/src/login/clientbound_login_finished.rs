use alloc::string::String;
use alloc::vec::Vec;

use bytebuf::{
    ByteBufReader,
    ByteBufWriter,
};
use packet::Packet;
use packet::error::PacketError;

use crate::types::{
    Property,
    Uuid,
};

#[derive(Debug)]
pub struct ClientboundLoginFinished {
    pub uuid: Uuid,
    pub username: String,
    pub properties: Vec<Property>,
}

impl ClientboundLoginFinished {
    const ID: i32 = 0x02;
}

impl TryFrom<&Packet> for ClientboundLoginFinished {
    type Error = PacketError;

    fn try_from(value: &Packet) -> Result<Self, Self::Error> {
        if value.id != Self::ID {
            return Err(PacketError::InvalidId(value.id));
        }

        let mut reader = ByteBufReader::new(&value.data);

        Ok(Self {
            uuid: reader.read()?,
            username: reader.read()?,
            properties: reader.read()?,
        })
    }
}

impl From<&ClientboundLoginFinished> for Packet {
    fn from(value: &ClientboundLoginFinished) -> Self {
        let buf = Vec::new();
        let mut writer = ByteBufWriter::new(buf);

        writer.write(value.uuid);
        writer.write(&value.username);
        writer.write(&value.properties);

        Self {
            id: ClientboundLoginFinished::ID,
            data: writer.into_inner(),
        }
    }
}
