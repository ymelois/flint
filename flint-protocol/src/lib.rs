//! Flint protocol crate.

pub mod dec;
pub mod enc;
pub mod types;

use bytes::BytesMut;
use tokio_util::codec::{
    Decoder,
    Encoder,
};

use crate::dec::{
    Decode as _,
    Error as DecodeError,
};
use crate::enc::{
    Encode as _,
    Error as EncodeError,
};
use crate::types::RawPacket;

/// Protocol data frame codec.
pub struct PacketCodec;

impl Decoder for PacketCodec {
    type Item = RawPacket;
    type Error = DecodeError;

    fn decode(
        &mut self,
        src: &mut BytesMut,
    ) -> Result<Option<Self::Item>, Self::Error> {
        match RawPacket::decode(src) {
            Ok(res) => Ok(Some(res)),
            Err(DecodeError::Incomplete {
                requested,
                available,
            }) => {
                src.reserve(requested.saturating_sub(available));
                Ok(None)
            }
            Err(err) => Err(err),
        }
    }
}

impl Encoder<RawPacket> for PacketCodec {
    type Error = EncodeError;

    fn encode(
        &mut self,
        item: RawPacket,
        dst: &mut BytesMut,
    ) -> Result<(), Self::Error> {
        item.encode(dst);
        Ok(())
    }
}
