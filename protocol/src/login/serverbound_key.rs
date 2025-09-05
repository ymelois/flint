use alloc::vec::Vec;

use bytebuf::{
    ByteBufReader,
    ByteBufWriter,
};
use packet::Packet;
use packet::error::PacketError;

#[derive(Debug)]
pub struct ServerboundKey {
    pub shared_secret: Vec<u8>,
    pub verify_token: Vec<u8>,
}

impl ServerboundKey {
    const ID: i32 = 0x01;
}

impl TryFrom<&Packet> for ServerboundKey {
    type Error = PacketError;

    fn try_from(value: &Packet) -> Result<Self, Self::Error> {
        if value.id != Self::ID {
            return Err(PacketError::InvalidId(value.id));
        }

        let mut reader = ByteBufReader::new(&value.data);

        Ok(Self {
            shared_secret: reader.read()?,
            verify_token: reader.read()?,
        })
    }
}

impl From<&ServerboundKey> for Packet {
    fn from(value: &ServerboundKey) -> Self {
        let mut writer = ByteBufWriter::new(Vec::new());

        writer.write(&value.shared_secret);
        writer.write(&value.verify_token);

        Packet {
            id: ServerboundKey::ID,
            data: writer.into_inner(),
        }
    }
}
