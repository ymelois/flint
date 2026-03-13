use crate::dec::{
    Decode,
    Decoder,
};
use crate::enc::{
    Encode,
    Encoder,
};
use crate::error::Error;
use crate::types::TextComponent;

#[derive(Debug)]
pub struct ServerLinks {
    pub links: Vec<Link>,
}

impl Decode for ServerLinks {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            links: decoder.decode_vec_with(Link::decode)?,
        })
    }
}

impl Encode for ServerLinks {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_slice_with(&self.links, |encoder, link| link.encode(encoder))?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct Link {
    pub label: Label,
    pub url: String,
}

impl Decode for Link {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        Ok(Self {
            label: Label::decode(decoder)?,
            url: decoder.decode_string()?,
        })
    }
}

impl Encode for Link {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        self.label.encode(encoder)?;
        encoder.encode_str(&self.url)?;
        Ok(())
    }
}

#[derive(Debug)]
pub enum Label {
    Enum(LabelEnum),
    Custom(TextComponent),
}

impl Decode for Label {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        let is_enum = decoder.decode_bool()?;
        if is_enum {
            Ok(Label::Enum(LabelEnum::decode(decoder)?))
        } else {
            Ok(Label::Custom(TextComponent::decode(decoder)?))
        }
    }
}

impl Encode for Label {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        match self {
            Label::Enum(enum_label) => {
                encoder.encode_bool(true)?;
                enum_label.encode(encoder)?;
            }
            Label::Custom(text_component) => {
                encoder.encode_bool(false)?;
                text_component.encode(encoder)?;
            }
        }
        Ok(())
    }
}

#[derive(Debug)]
pub enum LabelEnum {
    BugReport,
    CommunityGuidelines,
    Support,
    Status,
    Feedback,
    Community,
    Website,
    Forum,
    News,
    Announcements,
}

impl Decode for LabelEnum {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        let value = decoder.decode_varint()?;
        match value {
            0 => Ok(Self::BugReport),
            1 => Ok(Self::CommunityGuidelines),
            2 => Ok(Self::Support),
            3 => Ok(Self::Status),
            4 => Ok(Self::Feedback),
            5 => Ok(Self::Community),
            6 => Ok(Self::Website),
            7 => Ok(Self::Forum),
            8 => Ok(Self::News),
            9 => Ok(Self::Announcements),
            _ => Err(Error::custom(format!("Invalid label: {value}"))),
        }
    }
}

impl Encode for LabelEnum {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        encoder.encode_varint(match self {
            Self::BugReport => 0,
            Self::CommunityGuidelines => 1,
            Self::Support => 2,
            Self::Status => 3,
            Self::Feedback => 4,
            Self::Community => 5,
            Self::Website => 6,
            Self::Forum => 7,
            Self::News => 8,
            Self::Announcements => 9,
        })?;
        Ok(())
    }
}
