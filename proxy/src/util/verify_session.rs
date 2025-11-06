use anyhow::{
    Result,
    anyhow,
};
use protocol::types::Property;
use serde_derive::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct Payload {
    #[serde(rename = "id")]
    _id: Uuid,
    #[serde(rename = "name")]
    _name: String,
    pub properties: Vec<Property>,
}

pub fn verify_session<U, S>(
    username: U,
    server_id_hash: S,
) -> Result<Payload>
where
    U: AsRef<str>,
    S: AsRef<str>,
{
    let username = username.as_ref();
    let server_id_hash = server_id_hash.as_ref();

    let base_url = "https://sessionserver.mojang.com/session/minecraft/hasJoined";
    let url = format!("{base_url}?username={username}&serverId={server_id_hash}");

    let response = reqwest::blocking::get(url)?;

    if response.status() != reqwest::StatusCode::OK {
        return Err(anyhow!("session server error: {}", response.status()));
    }

    let payload: Payload = response.json()?;

    Ok(payload)
}
