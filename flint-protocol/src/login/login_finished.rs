//! Clientbound Login Finished packet.
//!
//! Sent by the server to the client after authentication succeeds,
//! containing the authenticated player's game profile.

use bytes::{
    Buf,
    BufMut,
};

use crate::dec::Decode;
use crate::enc::Encode;
use crate::error::Error;
use crate::types::GameProfile;

/// Clientbound packet signalling that the login phase is complete.
///
/// Carries the authenticated [`GameProfile`] (UUID, name, and signed
/// properties). After the client acknowledges this packet, the connection
/// transitions to the configuration state.
#[derive(Debug, Clone)]
pub struct LoginFinished {
    /// The authenticated player profile.
    pub game_profile: GameProfile,
}

impl Decode for LoginFinished {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        Ok(Self {
            game_profile: GameProfile::decode(src)?,
        })
    }
}

impl Encode for LoginFinished {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        self.game_profile.encode(dst)?;
        Ok(())
    }
}
