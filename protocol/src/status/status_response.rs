use miniserde::{
    Deserialize,
    Serialize,
};
use uuid::Uuid;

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

#[derive(Debug)]
pub struct StatusResponse {
    pub response: Response,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Response {
    pub version: Version,
    pub players: Option<Players>,
    pub description: Option<Description>,
    pub favicon: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Version {
    pub name: String,
    pub protocol: usize,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Players {
    pub max: usize,
    pub online: usize,
    pub sample: Option<Vec<Player>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Player {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct Description {
    pub text: String,
    pub color: Option<String>,
    pub extra: Option<Vec<Description>>,
}

impl Deserialize for Description {
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        miniserde::make_place!(Place);

        impl miniserde::de::Visitor for Place<Description> {
            fn string(
                &mut self,
                s: &str,
            ) -> miniserde::Result<()> {
                self.out = Some(Description {
                    text: s.to_owned(),
                    color: None,
                    extra: None,
                });
                Ok(())
            }

            fn map(&mut self) -> miniserde::Result<Box<dyn miniserde::de::Map + '_>> {
                Ok(Box::new(DescriptionBuilder {
                    out: &mut self.out,
                    text: None,
                    color: None,
                    extra: None,
                }))
            }
        }

        struct DescriptionBuilder<'de> {
            out: &'de mut Option<Description>,
            text: Option<String>,
            color: Option<String>,
            extra: Option<Vec<Description>>,
        }

        impl miniserde::de::Map for DescriptionBuilder<'_> {
            fn key(
                &mut self,
                k: &str,
            ) -> miniserde::Result<&mut dyn miniserde::de::Visitor> {
                match k {
                    "text" => Ok(Deserialize::begin(&mut self.text)),
                    "color" => Ok(Deserialize::begin(&mut self.color)),
                    "extra" => Ok(Deserialize::begin(&mut self.extra)),
                    _ => Err(miniserde::Error),
                }
            }

            fn finish(&mut self) -> miniserde::Result<()> {
                if let Some(text) = self.text.take() {
                    *self.out = Some(Description {
                        text,
                        color: self.color.take(),
                        extra: self.extra.take(),
                    });
                    Ok(())
                } else {
                    Err(miniserde::Error)
                }
            }
        }

        Place::new(out)
    }
}

impl Decode for StatusResponse {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self> {
        let raw_response = decoder.decode_string()?;
        let response = miniserde::json::from_str(&raw_response)
            .map_err(|_| Error::custom("Malformed JSON".to_owned()))?;

        Ok(Self {
            response,
        })
    }
}

impl Encode for StatusResponse {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) {
        let raw_response = miniserde::json::to_string(&self.response);

        encoder.encode_str(&raw_response);
    }
}
