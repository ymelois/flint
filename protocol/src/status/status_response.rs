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
use crate::types::TextComponent;

#[derive(Debug)]
pub struct StatusResponse {
    pub response: Response,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Response {
    pub version: Version,
    pub players: Option<Players>,
    pub description: Option<TextComponent>,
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

impl Decode for StatusResponse {
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self> {
        let raw_response = decoder.decode_string()?;
        let response = miniserde::json::from_str(&raw_response)
            .map_err(|_| Error::custom("Malformed JSON"))?;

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
