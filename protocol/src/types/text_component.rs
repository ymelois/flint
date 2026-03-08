use std::fmt;

use serde::{
    Deserialize,
    Serialize,
    de,
};

use crate::dec::{
    Decode,
    Decoder,
};
use crate::enc::{
    Encode,
    Encoder,
};
use crate::error::Error;

#[derive(Debug, Serialize)]
pub struct TextComponent {
    pub text: String,
    pub color: Option<String>,
    pub extra: Option<Vec<TextComponent>>,
}

impl Decode for TextComponent {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, Error> {
        let raw = decoder.decode_string()?;
        let value = serde_json::from_str(&raw)?;
        Ok(value)
    }
}

impl Encode for TextComponent {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), Error> {
        let raw = serde_json::to_string(&self)?;
        encoder.encode_str(&raw)?;
        Ok(())
    }
}

impl<'de> Deserialize<'de> for TextComponent {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_any(TextComponentVisitor)
    }
}

struct TextComponentVisitor;

impl<'de> de::Visitor<'de> for TextComponentVisitor {
    type Value = TextComponent;

    fn expecting(
        &self,
        formatter: &mut fmt::Formatter,
    ) -> fmt::Result {
        formatter.write_str("a text component")
    }

    fn visit_str<E>(
        self,
        v: &str,
    ) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(TextComponent {
            text: v.to_owned(),
            color: None,
            extra: None,
        })
    }

    fn visit_string<E>(
        self,
        v: String,
    ) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(TextComponent {
            text: v,
            color: None,
            extra: None,
        })
    }

    fn visit_seq<A>(
        self,
        mut seq: A,
    ) -> Result<Self::Value, A::Error>
    where
        A: de::SeqAccess<'de>,
    {
        let mut result: TextComponent = seq
            .next_element()?
            .ok_or_else(|| de::Error::invalid_length(0, &self))?;

        let mut vec = match seq.size_hint() {
            Some(size) => Vec::with_capacity(size),
            None => Vec::new(),
        };

        while let Some(elem) = seq.next_element()? {
            vec.push(elem);
        }

        if !vec.is_empty() {
            match &mut result.extra {
                None => result.extra = Some(vec),
                Some(extra) => extra.extend(vec),
            }
        }

        Ok(result)
    }

    fn visit_map<A>(
        self,
        mut map: A,
    ) -> Result<Self::Value, A::Error>
    where
        A: de::MapAccess<'de>,
    {
        let mut text: Option<String> = None;
        let mut color: Option<String> = None;
        let mut extra: Option<Vec<TextComponent>> = None;

        while let Some(key) = map.next_key()? {
            match key {
                "text" => text = Some(map.next_value()?),
                "color" => color = Some(map.next_value()?),
                "extra" => extra = Some(map.next_value()?),
                _ => {}
            }
        }

        let text = text.ok_or_else(|| de::Error::missing_field("text"))?;

        Ok(TextComponent {
            text,
            color,
            extra,
        })
    }
}
