use crate::dec::{
    Decode,
    Decoder,
};
use crate::enc::{
    Encode,
    Encoder,
};
use crate::error::{
    Error,
    Result,
};
use crate::types::TextComponent;

#[derive(Debug)]
pub struct ServerLinks {
    pub links: Vec<Link>,
}

impl Decode for ServerLinks {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self> {
        Ok(Self {
            links: decoder.decode_vec()?,
        })
    }
}

impl Encode for ServerLinks {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) {
        encoder.encode_array(&self.links);
    }
}

#[derive(Debug)]
pub struct Link {
    pub label: Label,
    pub url: String,
}

impl Decode for Link {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self> {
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
    ) {
        self.label.encode(encoder);
        encoder.encode_str(&self.url);
    }
}

#[derive(Debug)]
pub enum Label {
    Enum(LabelEnum),
    Custom(TextComponent),
}

impl Decode for Label {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self> {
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
    ) {
        match self {
            Label::Enum(enum_label) => {
                encoder.encode_bool(true);
                enum_label.encode(encoder);
            }
            Label::Custom(text_component) => {
                encoder.encode_bool(false);
                text_component.encode(encoder);
            }
        }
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
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self> {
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
    ) {
        encoder.encode_varint(match self {
            LabelEnum::BugReport => 0,
            LabelEnum::CommunityGuidelines => 1,
            LabelEnum::Support => 2,
            LabelEnum::Status => 3,
            LabelEnum::Feedback => 4,
            LabelEnum::Community => 5,
            LabelEnum::Website => 6,
            LabelEnum::Forum => 7,
            LabelEnum::News => 8,
            LabelEnum::Announcements => 9,
        });
    }
}
