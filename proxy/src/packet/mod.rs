mod reader;
mod writer;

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
