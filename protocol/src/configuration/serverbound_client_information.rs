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
pub struct ServerboundClientInformation {
    pub locale: String,
    pub view_distance: i8,
    pub chat_mode: ChatMode,
    pub chat_colors: bool,
    pub displayed_skin_parts: u8,
    pub main_hand: MainHand,
    pub enable_text_filtering: bool,
    pub allow_server_listings: bool,
    pub particle_status: ParticleStatus,
}

impl ServerboundClientInformation {
    const ID: i32 = 0x00;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatMode {
    Enabled,
    CommandsOnly,
    Hidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainHand {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleStatus {
    All,
    Decreased,
    Minimal,
}

impl TryFrom<&Packet> for ServerboundClientInformation {
    type Error = PacketError;

    fn try_from(value: &Packet) -> Result<Self, Self::Error> {
        if value.id != Self::ID {
            return Err(PacketError::InvalidId(value.id));
        }

        let mut reader = ByteBufReader::new(&value.data);

        Ok(Self {
            locale: reader.read()?,
            view_distance: reader.read()?,
            chat_mode: reader.read()?,
            chat_colors: reader.read()?,
            displayed_skin_parts: reader.read()?,
            main_hand: reader.read()?,
            enable_text_filtering: reader.read()?,
            allow_server_listings: reader.read()?,
            particle_status: reader.read()?,
        })
    }
}

impl From<&ServerboundClientInformation> for Packet {
    fn from(value: &ServerboundClientInformation) -> Self {
        let buf = Vec::new();
        let mut writer = ByteBufWriter::new(buf);

        writer.write(&value.locale);
        writer.write(value.view_distance);
        writer.write(value.chat_mode);
        writer.write(value.chat_colors);
        writer.write(value.displayed_skin_parts);
        writer.write(value.main_hand);
        writer.write(value.enable_text_filtering);
        writer.write(value.allow_server_listings);
        writer.write(value.particle_status);

        Self {
            id: ServerboundClientInformation::ID,
            data: writer.into_inner(),
        }
    }
}

impl ByteBufRead for ChatMode {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self, BufError> {
        let value = reader.read_varint()?;
        match value {
            0 => Ok(Self::Enabled),
            1 => Ok(Self::CommandsOnly),
            2 => Ok(Self::Hidden),
            _ => Err(BufError::InvalidVariant),
        }
    }
}

impl ByteBufWrite for ChatMode {
    fn write(
        &self,
        writer: &mut bytebuf::ByteBufWriter,
    ) {
        match self {
            Self::Enabled => writer.write_varint(0),
            Self::CommandsOnly => writer.write_varint(1),
            Self::Hidden => writer.write_varint(2),
        }
    }
}

impl ByteBufRead for MainHand {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self, BufError> {
        let value = reader.read_varint()?;
        match value {
            0 => Ok(Self::Left),
            1 => Ok(Self::Right),
            _ => Err(BufError::InvalidVariant),
        }
    }
}

impl ByteBufWrite for MainHand {
    fn write(
        &self,
        writer: &mut bytebuf::ByteBufWriter,
    ) {
        match self {
            Self::Left => writer.write_varint(0),
            Self::Right => writer.write_varint(1),
        }
    }
}

impl ByteBufRead for ParticleStatus {
    fn read(reader: &mut ByteBufReader<'_>) -> Result<Self, BufError> {
        let value = reader.read_varint()?;
        match value {
            0 => Ok(Self::All),
            1 => Ok(Self::Decreased),
            2 => Ok(Self::Minimal),
            _ => Err(BufError::InvalidVariant),
        }
    }
}

impl ByteBufWrite for ParticleStatus {
    fn write(
        &self,
        writer: &mut bytebuf::ByteBufWriter,
    ) {
        match self {
            Self::All => writer.write_varint(0),
            Self::Decreased => writer.write_varint(1),
            Self::Minimal => writer.write_varint(2),
        }
    }
}
