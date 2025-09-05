use alloc::string::String;
use alloc::vec::Vec;

use bytebuf::reader::ByteBufRead;
use bytebuf::writer::ByteBufWrite;
use bytebuf::{
    BufError,
    ByteBufReader,
    ByteBufWriter,
};
use packet::Packet;
use packet::error::PacketError;

#[derive(Debug)]
pub struct ServerboundHandshake {
    pub protocol_version: i32,
    pub server_address: String,
    pub server_port: u16,
    pub intent: Intent,
}

impl ServerboundHandshake {
    const ID: i32 = 0x00;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    Status,
    Login,
    Transfer,
}

impl TryFrom<&Packet> for ServerboundHandshake {
    type Error = PacketError;

    fn try_from(value: &Packet) -> Result<Self, Self::Error> {
        if value.id != Self::ID {
            return Err(PacketError::InvalidId(value.id));
        }

        let mut reader = ByteBufReader::new(&value.data);

        Ok(Self {
            protocol_version: reader.read_varint()?,
            server_address: reader.read()?,
            server_port: reader.read()?,
            intent: reader.read()?,
        })
    }
}

impl From<&ServerboundHandshake> for Packet {
    fn from(value: &ServerboundHandshake) -> Self {
        let buf = Vec::new();
        let mut writer = ByteBufWriter::new(buf);

        writer.write_varint(value.protocol_version);
        writer.write(&value.server_address);
        writer.write(value.server_port);
        writer.write(value.intent);

        Self {
            id: ServerboundHandshake::ID,
            data: writer.into_inner(),
        }
    }
}

impl ByteBufRead for Intent {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self, BufError> {
        let value = reader.read_varint()?;
        match value {
            1 => Ok(Self::Status),
            2 => Ok(Self::Login),
            3 => Ok(Self::Transfer),
            _ => Err(BufError::InvalidVariant),
        }
    }
}

impl ByteBufWrite for Intent {
    fn write(
        &self,
        writer: &mut bytebuf::ByteBufWriter,
    ) {
        match self {
            Self::Status => writer.write_varint(1),
            Self::Login => writer.write_varint(2),
            Self::Transfer => writer.write_varint(3),
        }
    }
}
