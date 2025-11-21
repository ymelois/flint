use packet_io::{
    Packet,
    PacketId,
};
use protocol::dec::{
    Decode,
    from_bytes,
};
use protocol::enc::{
    Encode,
    to_bytes,
};

use crate::error::{
    Error,
    Result,
};

pub trait ToPacket: PacketId + Encode + Sized {
    fn to_packet(&self) -> Packet<'_> {
        let packet_data = to_bytes(self);
        Packet::new_owned(Self::ID, packet_data)
    }
}

impl<T> ToPacket for T where T: PacketId + Encode + Sized {}

pub trait FromPacket: PacketId + Decode {
    fn from_packet(packet: &Packet<'_>) -> Result<Self> {
        let packet_id = packet.id();
        if packet_id == Self::ID {
            Ok(from_bytes(packet.data())?)
        } else {
            Err(Error::InvalidPacket {
                id: packet_id,
            })
        }
    }
}

impl<T> FromPacket for T where T: PacketId + Decode {}
