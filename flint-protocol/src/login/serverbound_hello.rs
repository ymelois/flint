//! Serverbound Hello packet.
//!
//! The first packet sent by the client during the login phase, declaring
//! the player's username and profile UUID.

use bytes::{
    Buf,
    BufMut,
};
use uuid::Uuid;

use crate::dec::Decode;
use crate::enc::Encode;
use crate::error::Error;
use crate::types::PeekBuf;

/// Serverbound login hello, sent by the client to begin authentication.
#[derive(Debug)]
pub struct ServerboundHello {
    /// The player's username (max 16 characters).
    pub name: String,
    /// The player's profile UUID.
    pub profile_id: Uuid,
}

impl Decode for ServerboundHello {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        let mut peek = PeekBuf::new(src);

        let name = String::decode(&mut peek)?;
        let uuid = Uuid::decode(&mut peek)?;

        src.advance(peek.consumed());

        Ok(Self {
            name,
            profile_id: uuid,
        })
    }
}

impl Encode for ServerboundHello {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        self.name.encode(dst)?;
        self.profile_id.encode(dst)?;
        Ok(())
    }
}
