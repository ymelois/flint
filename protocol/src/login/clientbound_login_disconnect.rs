use alloc::vec::Vec;

use bytebuf::{
    ByteBufReader,
    ByteBufWriter,
};
use packet::Packet;
use packet::error::PacketError;

#[derive(Debug)]
pub struct ClientboundLoginDisconnect {
    #[cfg(feature = "json")]
    pub reason: json::JsonValue,
    #[cfg(not(feature = "json"))]
    pub reason: alloc::string::String,
}

impl ClientboundLoginDisconnect {
    const ID: i32 = 0x00;
}

impl TryFrom<&Packet> for ClientboundLoginDisconnect {
    type Error = PacketError;

    fn try_from(value: &Packet) -> Result<Self, Self::Error> {
        if value.id != Self::ID {
            return Err(PacketError::InvalidId(value.id));
        }

        let mut reader = ByteBufReader::new(&value.data);

        Ok(Self {
            reason: reader.read()?,
        })
    }
}

impl From<&ClientboundLoginDisconnect> for Packet {
    fn from(value: &ClientboundLoginDisconnect) -> Self {
        let buf = Vec::new();
        let mut writer = ByteBufWriter::new(buf);

        writer.write(&value.reason);

        Self {
            id: ClientboundLoginDisconnect::ID,
            data: writer.into_inner(),
        }
    }
}
