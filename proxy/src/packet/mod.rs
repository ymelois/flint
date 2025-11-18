mod channel;
mod reader;
mod writer;

pub use channel::PacketChannel;
use protocol::dec::{
    Decode,
    from_bytes,
};
use protocol::enc::{
    Encode,
    to_bytes,
};
pub use reader::PacketReader;
pub use writer::PacketWriter;

use crate::error::{
    Error,
    Result,
};

#[derive(Debug)]
pub enum Packet<'packet_ref> {
    Ref { id: i32, data: &'packet_ref [u8] },
    Owned { id: i32, data: Vec<u8> },
}

impl<'packet_ref> Packet<'packet_ref> {
    pub fn new_ref(
        id: i32,
        data: &'packet_ref [u8],
    ) -> Self {
        Packet::Ref {
            id,
            data,
        }
    }

    pub fn new_owned(
        id: i32,
        data: Vec<u8>,
    ) -> Self {
        Packet::Owned {
            id,
            data,
        }
    }

    pub fn id(&self) -> i32 {
        match self {
            Packet::Ref {
                id, ..
            }
            | Packet::Owned {
                id, ..
            } => *id,
        }
    }

    pub fn data(&self) -> &[u8] {
        match self {
            Packet::Ref {
                data, ..
            } => data,
            Packet::Owned {
                data, ..
            } => data,
        }
    }
}

impl<'packet_ref> AsRef<Packet<'packet_ref>> for Packet<'packet_ref> {
    fn as_ref(&self) -> &Packet<'packet_ref> { self }
}

impl<'packet_ref> AsMut<Packet<'packet_ref>> for Packet<'packet_ref> {
    fn as_mut(&mut self) -> &mut Packet<'packet_ref> { self }
}

pub trait PacketId {
    const ID: i32;
}

pub trait ToPacket: PacketId + Encode + Sized {
    fn to_packet(&self) -> Packet<'_> {
        let packet_data = to_bytes(self);
        Packet::new_owned(Self::ID, packet_data)
    }
}

pub trait FromPacket: PacketId + Decode {
    fn from_packet(packet: &Packet<'_>) -> Result<Self> {
        let packet_id = packet.id();
        if packet_id == Self::ID {
            Ok(from_bytes(packet.data())?)
        } else {
            Err(Error::InvalidPacketId(packet_id))
        }
    }
}

macro_rules! impl_packet {
    ($struct:ident[ID = $id:expr]) => {
        impl $crate::packet::PacketId for $struct {
            const ID: i32 = $id;
        }

        impl $crate::packet::ToPacket for $struct {}

        impl $crate::packet::FromPacket for $struct {}
    };
}
