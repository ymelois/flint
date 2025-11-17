use miniserde::Deserialize;
use protocol::login::login_finished::Property;
use uuid::Uuid;

use crate::error::{
    Error,
    Result,
};

#[derive(Debug, Deserialize)]
pub struct Payload {
    pub id: Uuid,
    pub name: String,
    pub properties: Vec<Property>,
}

pub async fn verify_session<U, S>(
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

    let response = reqwest::get(url).await?;

    if response.status() != reqwest::StatusCode::OK {
        return Err(Error::SessionServer {
            message: format!("got status {}", response.status()),
        });
    }

    let raw: String = response.text().await?;
    let payload: Payload = miniserde::json::from_str(&raw).map_err(|_| Error::SessionServer {
        message: "Malformed JSON".to_owned(),
    })?;

    Ok(payload)
}
