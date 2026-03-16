//! Text component type used for rich chat messages and server descriptions.

use std::fmt;

use bytes::{
    Buf,
    Bytes,
};
use serde::{
    Deserialize,
    Serialize,
    de,
};

use crate::dec::Decode;
use crate::enc::Encode;
use crate::error::Error;
use crate::types::Bounded;

/// Maximum size of a JSON text component on the wire, in bytes.
const MAX_TEXT_COMPONENT_SIZE: usize = 262_144;

/// A Minecraft JSON text component supporting recursive styling.
///
/// Can be deserialized from a plain string, an array, or a JSON object.
#[derive(Debug, Serialize)]
pub struct TextComponent {
    /// The content of this component.
    #[serde(flatten)]
    pub content: Content,
    /// Optional colour name or hex string (e.g. `"#d34516"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Optional child components inheriting this component's style.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra: Option<Vec<TextComponent>>,
}

/// The content kind of a text component.
#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Content {
    /// Literal text.
    Literal {
        /// The raw text string.
        text: String,
    },
    /// A translation key resolved by the client.
    Translatable {
        /// The translation key
        /// (e.g. `"multiplayer.disconnect.transfers_disabled"`).
        translate: String,
    },
}

impl TextComponent {
    /// Creates a literal text component.
    pub fn literal(text: impl Into<String>) -> Self {
        Self {
            content: Content::Literal {
                text: text.into(),
            },
            color: None,
            extra: None,
        }
    }

    /// Creates a translatable text component from a translation key.
    pub fn translatable(key: impl Into<String>) -> Self {
        Self {
            content: Content::Translatable {
                translate: key.into(),
            },
            color: None,
            extra: None,
        }
    }
}

impl Decode for TextComponent {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        let bytes = Bounded::<Bytes, MAX_TEXT_COMPONENT_SIZE>::decode(src)?;
        let value = serde_json::from_slice(bytes.chunk())?;
        Ok(value)
    }
}

impl Encode for TextComponent {
    fn encode<B: bytes::BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        let bytes = serde_json::to_vec(&self)?;
        let bytes = Bounded::<Bytes, MAX_TEXT_COMPONENT_SIZE>(Bytes::from(bytes));
        bytes.encode(dst)?;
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

/// Visitor for deserializing text components from strings, arrays, or objects.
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
        Ok(TextComponent::literal(v))
    }

    fn visit_string<E>(
        self,
        v: String,
    ) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(TextComponent::literal(v))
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
        let mut translate: Option<String> = None;
        let mut color: Option<String> = None;
        let mut extra: Option<Vec<TextComponent>> = None;

        while let Some(key) = map.next_key()? {
            match key {
                "text" => text = Some(map.next_value()?),
                "translate" => translate = Some(map.next_value()?),
                "color" => color = Some(map.next_value()?),
                "extra" => extra = Some(map.next_value()?),
                _ => {}
            }
        }

        let content = if let Some(translate) = translate {
            Content::Translatable {
                translate,
            }
        } else {
            let text = text.ok_or_else(|| de::Error::missing_field("text"))?;
            Content::Literal {
                text,
            }
        };

        Ok(TextComponent {
            content,
            color,
            extra,
        })
    }
}
