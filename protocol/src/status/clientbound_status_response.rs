use alloc::vec::Vec;

use bytebuf::{
    ByteBufReader,
    ByteBufWriter,
};
use packet::Packet;
use packet::error::PacketError;

#[derive(Debug)]
pub struct ClientboundStatusResponse {
    #[cfg(feature = "json")]
    pub response: json::JsonValue,
    #[cfg(not(feature = "json"))]
    pub response: alloc::string::String,
}

impl ClientboundStatusResponse {
    const ID: i32 = 0x00;
}

impl TryFrom<&Packet> for ClientboundStatusResponse {
    type Error = PacketError;

    fn try_from(value: &Packet) -> Result<Self, Self::Error> {
        if value.id != Self::ID {
            return Err(PacketError::InvalidId(value.id));
        }

        let mut reader = ByteBufReader::new(&value.data);

        Ok(Self {
            response: reader.read()?,
        })
    }
}

impl From<&ClientboundStatusResponse> for Packet {
    fn from(value: &ClientboundStatusResponse) -> Self {
        let buf = Vec::new();
        let mut writer = ByteBufWriter::new(buf);

        writer.write(&value.response);

        Self {
            id: ClientboundStatusResponse::ID,
            data: writer.into_inner(),
        }
    }
}
