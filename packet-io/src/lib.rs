mod duplex;
mod reader;
mod writer;

pub use duplex::PacketDuplex;
pub use reader::PacketReader;
pub use writer::PacketWriter;

#[derive(Debug)]
pub enum Packet<'packet_ref> {
    Ref { id: i32, data: &'packet_ref [u8] },
    Owned { id: i32, data: Vec<u8> },
    LegacyRef { data: &'packet_ref [u8] },
    LegacyOwned { data: Vec<u8> },
}

impl<'packet_ref> Packet<'packet_ref> {
    #[must_use]
    pub fn new_ref(
        id: i32,
        data: &'packet_ref [u8],
    ) -> Self {
        Packet::Ref {
            id,
            data,
        }
    }

    #[must_use]
    pub fn new_owned(
        id: i32,
        data: Vec<u8>,
    ) -> Self {
        Packet::Owned {
            id,
            data,
        }
    }

    #[must_use]
    pub fn is_legacy(&self) -> bool {
        matches!(self, Packet::LegacyRef { .. } | Packet::LegacyOwned { .. })
    }

    #[must_use]
    pub fn id(&self) -> i32 {
        match self {
            Packet::Ref {
                id, ..
            } => *id,
            Packet::Owned {
                id, ..
            } => *id,
            Packet::LegacyRef {
                ..
            } => unimplemented!(),
            Packet::LegacyOwned {
                ..
            } => unimplemented!(),
        }
    }

    #[must_use]
    pub fn data(&self) -> &[u8] {
        match self {
            Packet::Ref {
                data, ..
            } => data,
            Packet::Owned {
                data, ..
            } => data,
            Packet::LegacyRef {
                data, ..
            } => data,
            Packet::LegacyOwned {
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

#[macro_export]
macro_rules! impl_packet_id {
    ($struct:ident, $id:expr) => {
        impl $crate::PacketId for $struct {
            const ID: i32 = $id;
        }
    };
}
