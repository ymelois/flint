//! Clientbound Configuration Disconnect packet.
//!
//! Sent by the server during the configuration phase to terminate the
//! connection with a reason displayed to the client.

use bytes::{
    Buf,
    BufMut,
};

use crate::dec::Decode;
use crate::enc::Encode;
use crate::error::Error;
use crate::types::TextComponent;

/// Clientbound packet that disconnects the client during configuration.
///
/// The reason is a JSON text component displayed to the client.
#[derive(Debug)]
pub struct ConfigurationDisconnect {
    /// The disconnect reason shown to the client.
    pub reason: TextComponent,
}

impl Decode for ConfigurationDisconnect {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        Ok(Self {
            reason: TextComponent::decode(src)?,
        })
    }
}

impl Encode for ConfigurationDisconnect {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        self.reason.encode(dst)?;
        Ok(())
    }
}
