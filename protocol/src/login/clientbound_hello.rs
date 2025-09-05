use alloc::string::String;
use alloc::vec::Vec;

use bytebuf::{
    ByteBufReader,
    ByteBufWriter,
};
use packet::Packet;
use packet::error::PacketError;

#[derive(Debug)]
pub struct ClientboundHello {
    pub server_id: String,
    pub public_key: Vec<u8>,
    pub verify_token: Vec<u8>,
    pub should_authenticate: bool,
}

impl ClientboundHello {
    const ID: i32 = 0x01;
}

impl TryFrom<&Packet> for ClientboundHello {
    type Error = PacketError;

    fn try_from(value: &Packet) -> Result<Self, Self::Error> {
        if value.id != Self::ID {
            return Err(PacketError::InvalidId(value.id));
        }

        let mut reader = ByteBufReader::new(&value.data);

        Ok(Self {
            server_id: reader.read()?,
            public_key: reader.read()?,
            verify_token: reader.read()?,
            should_authenticate: reader.read()?,
        })
    }
}

impl From<&ClientboundHello> for Packet {
    fn from(value: &ClientboundHello) -> Self {
        let buf = Vec::new();
        let mut writer = ByteBufWriter::new(buf);

        writer.write(&value.server_id);
        writer.write(&value.public_key);
        writer.write(&value.verify_token);
        writer.write(value.should_authenticate);

        Self {
            id: ClientboundHello::ID,
            data: writer.into_inner(),
        }
    }
}
