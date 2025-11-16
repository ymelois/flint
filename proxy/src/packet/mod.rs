mod reader;
mod writer;

use protocol::enc::{
    Encode,
    to_bytes,
};
pub use reader::PacketReader;
pub use writer::PacketWriter;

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

pub trait ToPacket: Encode + Sized {
    const ID: i32;

    fn to_packet(&self) -> Packet<'_> {
        let packet_data = to_bytes(self);
        Packet::new_owned(Self::ID, packet_data)
    }
}
