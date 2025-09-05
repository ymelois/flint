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

use crate::types::Uuid;

#[derive(Debug)]
pub struct ServerboundChatSessionUpdate {
    pub session_id: Uuid,
    pub public_key: ServerboundChatSessionUpdatePublicKey,
}

#[derive(Debug)]
pub struct ServerboundChatSessionUpdatePublicKey {
    pub expires_at: i64,
    pub public_key: Vec<u8>,
    pub key_signature: Vec<u8>,
}

impl ServerboundChatSessionUpdate {
    const ID: i32 = 0x09;
}

impl TryFrom<&Packet> for ServerboundChatSessionUpdate {
    type Error = PacketError;

    fn try_from(value: &Packet) -> Result<Self, Self::Error> {
        if value.id != Self::ID {
            return Err(PacketError::InvalidId(value.id));
        }

        let mut reader = ByteBufReader::new(&value.data);

        Ok(Self {
            session_id: reader.read()?,
            public_key: reader.read()?,
        })
    }
}

impl From<&ServerboundChatSessionUpdate> for Packet {
    fn from(value: &ServerboundChatSessionUpdate) -> Self {
        let mut writer = ByteBufWriter::new(Vec::new());

        writer.write(value.session_id);
        writer.write(&value.public_key);

        Self {
            id: ServerboundChatSessionUpdate::ID,
            data: writer.into_inner(),
        }
    }
}

impl ByteBufRead for ServerboundChatSessionUpdatePublicKey {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self, BufError> {
        Ok(Self {
            expires_at: reader.read()?,
            public_key: reader.read()?,
            key_signature: reader.read()?,
        })
    }
}

impl ByteBufWrite for ServerboundChatSessionUpdatePublicKey {
    fn write(
        &self,
        writer: &mut ByteBufWriter,
    ) {
        writer.write(self.expires_at);
        writer.write(&self.public_key);
        writer.write(&self.key_signature);
    }
}
