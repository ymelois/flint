//! Handshake state packets.
//!
//! The handshake is the first packet sent by the client. It declares the
//! protocol version, target server, and the intended next state (status,
//! login, or transfer).

use bytes::{
    Buf,
    BufMut,
};

use crate::dec::Decode;
use crate::enc::Encode;
use crate::error::Error;
use crate::types::{
    Bounded,
    PeekBuf,
    VarInt,
};

/// Serverbound handshake packet.
///
/// Always the first packet sent by the client on a new connection.
#[derive(Debug)]
pub struct Handshake {
    /// Protocol version number used by the client.
    pub protocol_version: VarInt,
    /// Hostname the client connected to, limited to 255 bytes.
    pub hostname: Bounded<String, 255>,
    /// Port the client connected to.
    pub port: u16,
    /// Desired next protocol state.
    pub intention: Intent,
}

impl Decode for Handshake {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        let mut peek = PeekBuf::new(src);

        let protocol_version = VarInt::decode(&mut peek)?;
        let hostname = Bounded::<String, 255>::decode(&mut peek)?;
        let port = u16::decode(&mut peek)?;
        let intention = Intent::decode(&mut peek)?;

        src.advance(peek.consumed());

        Ok(Self {
            protocol_version,
            hostname,
            port,
            intention,
        })
    }
}

impl Encode for Handshake {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        self.protocol_version.encode(dst)?;
        self.hostname.encode(dst)?;
        self.port.encode(dst)?;
        self.intention.encode(dst)?;
        Ok(())
    }
}

/// The client's intended next state after the handshake.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    /// Query server status and player count.
    Status,
    /// Begin the login sequence.
    Login,
    /// Transfer from another server (requires server-side opt-in).
    Transfer,
}

impl Decode for Intent {
    fn decode<B: Buf>(src: &mut B) -> Result<Self, Error> {
        let varint = VarInt::decode(src)?;
        match varint.0 {
            1 => Ok(Self::Status),
            2 => Ok(Self::Login),
            3 => Ok(Self::Transfer),
            _ => Err(Error::UnexpectedValue {
                reason: format!("Unexpected intention value: {varint:?}"),
            }),
        }
    }
}

impl Encode for Intent {
    fn encode<B: BufMut>(
        self,
        dst: &mut B,
    ) -> Result<(), Error> {
        let value = match self {
            Self::Status => 1,
            Self::Login => 2,
            Self::Transfer => 3,
        };
        let varint = VarInt(value);
        varint.encode(dst)?;
        Ok(())
    }
}
