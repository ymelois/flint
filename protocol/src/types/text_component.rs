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

#[derive(Debug, miniserde::Serialize)]
pub struct TextComponent {
    pub text: String,
    pub color: Option<String>,
    pub extra: Option<Vec<TextComponent>>,
}

impl Decode for TextComponent {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self> {
        let raw = decoder.decode_string()?;
        miniserde::json::from_str(&raw).map_err(|_| Error::custom("Malformed JSON"))
    }
}

impl Encode for TextComponent {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) {
        let raw = miniserde::json::to_string(&self);
        encoder.encode_str(&raw);
    }
}

impl miniserde::Deserialize for TextComponent {
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        use std::collections::VecDeque;

        use miniserde::de::{
            Deserialize,
            Map,
            Seq,
            Visitor,
        };
        use miniserde::{
            Error,
            Result,
            make_place,
        };

        make_place!(Place);

        impl Visitor for Place<TextComponent> {
            fn string(
                &mut self,
                s: &str,
            ) -> Result<()> {
                self.out = Some(TextComponent {
                    text: s.to_owned(),
                    color: None,
                    extra: None,
                });
                Ok(())
            }

            fn seq(&mut self) -> Result<Box<dyn Seq + '_>> {
                Ok(Box::new(TextComponentSeq {
                    out: &mut self.out,
                    vec: VecDeque::new(),
                    element: None,
                }))
            }

            fn map(&mut self) -> Result<Box<dyn Map + '_>> {
                Ok(Box::new(TextComponentMap {
                    out: &mut self.out,
                    text: None,
                    color: None,
                    extra: None,
                }))
            }
        }

        struct TextComponentSeq<'de> {
            out: &'de mut Option<TextComponent>,
            vec: VecDeque<TextComponent>,
            element: Option<TextComponent>,
        }

        impl Seq for TextComponentSeq<'_> {
            fn element(&mut self) -> Result<&mut dyn Visitor> {
                self.vec.extend(self.element.take());
                Ok(Deserialize::begin(&mut self.element))
            }

            fn finish(&mut self) -> Result<()> {
                self.vec.extend(self.element.take());
                if let Some(mut first) = self.vec.pop_front() {
                    match &mut first.extra {
                        None => first.extra = Some(self.vec.drain(..).collect()),
                        Some(extra) => extra.extend(self.vec.drain(..)),
                    }
                    *self.out = Some(first);
                    Ok(())
                } else {
                    Err(Error)
                }
            }
        }

        struct TextComponentMap<'de> {
            out: &'de mut Option<TextComponent>,
            text: Option<String>,
            color: Option<String>,
            extra: Option<Vec<TextComponent>>,
        }

        impl miniserde::de::Map for TextComponentMap<'_> {
            fn key(
                &mut self,
                k: &str,
            ) -> miniserde::Result<&mut dyn Visitor> {
                match k {
                    "text" => Ok(Deserialize::begin(&mut self.text)),
                    "color" => Ok(Deserialize::begin(&mut self.color)),
                    "extra" => Ok(Deserialize::begin(&mut self.extra)),
                    _ => Err(Error),
                }
            }

            fn finish(&mut self) -> miniserde::Result<()> {
                if let Some(text) = self.text.take() {
                    *self.out = Some(TextComponent {
                        text,
                        color: self.color.take(),
                        extra: self.extra.take(),
                    });
                    Ok(())
                } else {
                    Err(Error)
                }
            }
        }

        Place::new(out)
    }
}
