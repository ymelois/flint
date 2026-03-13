use crate::dec::{
    Decode,
    Decoder,
};
use crate::enc::{
    Encode,
    Encoder,
};
use crate::error::Error;

#[derive(Debug)]
pub struct ClientInformation {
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

impl Decode for ClientInformation {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            locale: decoder.decode_string()?,
            view_distance: decoder.decode_i8()?,
            chat_mode: ChatMode::decode(decoder)?,
            chat_colors: decoder.decode_bool()?,
            displayed_skin_parts: decoder.decode_u8()?,
            main_hand: MainHand::decode(decoder)?,
            enable_text_filtering: decoder.decode_bool()?,
            allow_server_listings: decoder.decode_bool()?,
            particle_status: ParticleStatus::decode(decoder)?,
        })
    }
}

impl Encode for ClientInformation {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_str(&self.locale)?;
        encoder.encode_i8(self.view_distance)?;
        self.chat_mode.encode(encoder)?;
        encoder.encode_bool(self.chat_colors)?;
        encoder.encode_u8(self.displayed_skin_parts)?;
        self.main_hand.encode(encoder)?;
        encoder.encode_bool(self.enable_text_filtering)?;
        encoder.encode_bool(self.allow_server_listings)?;
        self.particle_status.encode(encoder)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatMode {
    Enabled,
    CommandsOnly,
    Hidden,
}

impl Decode for ChatMode {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        let value = decoder.decode_varint()?;
        match value {
            0 => Ok(Self::Enabled),
            1 => Ok(Self::CommandsOnly),
            2 => Ok(Self::Hidden),
            _ => Err(Error::custom(format!("Invalid chat mode: {value}"))),
        }
    }
}

impl Encode for ChatMode {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_varint(match self {
            Self::Enabled => 0,
            Self::CommandsOnly => 1,
            Self::Hidden => 2,
        })?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainHand {
    Left,
    Right,
}

impl Decode for MainHand {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        let value = decoder.decode_varint()?;
        match value {
            0 => Ok(Self::Left),
            1 => Ok(Self::Right),
            _ => Err(Error::custom(format!("Invalid main hand: {value}"))),
        }
    }
}

impl Encode for MainHand {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_varint(match self {
            Self::Left => 0,
            Self::Right => 1,
        })?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleStatus {
    All,
    Decreased,
    Minimal,
}

impl Decode for ParticleStatus {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        let value = decoder.decode_varint()?;
        match value {
            0 => Ok(Self::All),
            1 => Ok(Self::Decreased),
            2 => Ok(Self::Minimal),
            _ => Err(Error::custom(format!("Invalid particle status: {value}"))),
        }
    }
}

impl Encode for ParticleStatus {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_varint(match self {
            Self::All => 0,
            Self::Decreased => 1,
            Self::Minimal => 2,
        })?;
        Ok(())
    }
}
