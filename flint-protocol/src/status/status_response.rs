//! Clientbound Status Response packet.

use bytes::{
    Buf,
    BufMut,
    Bytes,
};
use serde::{
    Deserialize,
    Serialize,
};
use uuid::Uuid;

use crate::dec::Decode;
use crate::enc::Encode;
use crate::error::Error;
use crate::types::{
    Bounded,
    TextComponent,
};

/// Clientbound status response containing the server's JSON status payload.
#[derive(Debug)]
pub struct StatusResponse {
    /// Parsed JSON response body.
    pub response: Response,
}

/// Server status payload serialized as JSON on the wire.
#[derive(Debug, Deserialize, Serialize)]
pub struct Response {
    /// Protocol version information.
    pub version: Version,
    /// Player count and optional sample list.
    pub players: Option<Players>,
    /// Server description displayed in the server list.
    pub description: Option<TextComponent>,
    /// Base64-encoded PNG server icon prefixed with `data:image/png;base64,`.
    pub favicon: Option<String>,
}

/// Protocol version advertised by the server.
#[derive(Debug, Deserialize, Serialize)]
pub struct Version {
    /// Human-readable version string (e.g. "1.21.8").
    pub name: String,
    /// Numeric protocol version number.
    pub protocol: usize,
}

/// Player count and optional sample of connected players.
#[derive(Debug, Deserialize, Serialize)]
pub struct Players {
    /// Maximum number of players allowed.
    pub max: usize,
    /// Number of players currently online.
    pub online: usize,
    /// Optional list of players shown in the server list tooltip.
    pub sample: Option<Vec<Player>>,
}

/// A player entry in the status response sample list.
#[derive(Debug, Deserialize, Serialize)]
pub struct Player {
    /// Player UUID.
    pub id: Uuid,
    /// Player display name.
    pub name: String,
}

impl Decode for StatusResponse {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        let bytes = Bounded::<Bytes, 32767>::decode(src)?;
        let response = serde_json::from_slice(bytes.chunk())?;

        Ok(Self {
            response,
        })
    }
}

impl Encode for StatusResponse {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        let bytes = serde_json::to_vec(&self.response)?;
        let bytes = Bounded::<Bytes, 32767>(Bytes::from(bytes));
        bytes.encode(dst)?;
        Ok(())
    }
}
