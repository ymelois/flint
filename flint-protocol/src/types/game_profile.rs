//! Minecraft game profile types.
//!
//! A [`GameProfile`] represents an authenticated player identity, containing
//! their UUID, username, and signed properties (typically skin textures).

use bytes::{
    Buf,
    BufMut,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::dec::Decode;
use crate::enc::Encode;
use crate::error::Error;
use crate::types::{
    PeekBuf,
    Prefixed,
};

/// An authenticated player profile from the Mojang session server.
#[derive(Debug, Clone)]
pub struct GameProfile {
    /// The player's unique identifier.
    pub id: Uuid,
    /// The player's username.
    pub name: String,
    /// Signed profile properties (e.g. skin textures).
    pub properties: Vec<Property>,
}

impl Decode for GameProfile {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        let mut peek = PeekBuf::new(src);

        let uuid = Uuid::decode(&mut peek)?;
        let username = String::decode(&mut peek)?;
        let properties = Vec::<Property>::decode(&mut peek)?;

        src.advance(peek.consumed());

        Ok(Self {
            id: uuid,
            name: username,
            properties,
        })
    }
}

impl Encode for GameProfile {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        self.id.encode(dst)?;
        self.name.encode(dst)?;
        self.properties.encode(dst)?;
        Ok(())
    }
}

/// A single signed property on a game profile.
///
/// Properties are key-value pairs with an optional cryptographic signature
/// from the Mojang session server. The most common property is `textures`,
/// which contains base64-encoded skin and cape data.
#[derive(Debug, Clone, Deserialize)]
pub struct Property {
    /// Property key (e.g. `"textures"`).
    pub name: String,
    /// Base64-encoded property value.
    pub value: String,
    /// Optional base64-encoded RSA signature from Mojang.
    pub signature: Prefixed<Option<String>>,
}

impl Decode for Property {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        let mut peek = PeekBuf::new(src);

        let name = String::decode(&mut peek)?;
        let value = String::decode(&mut peek)?;
        let signature = Prefixed::<Option<String>>::decode(&mut peek)?;

        src.advance(peek.consumed());

        Ok(Self {
            name,
            value,
            signature,
        })
    }
}

impl Encode for Property {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        self.name.encode(dst)?;
        self.value.encode(dst)?;
        self.signature.encode(dst)?;
        Ok(())
    }
}
