use crypto_stream::{
    AsyncCryptoReader,
    AsyncCryptoWriter,
};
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
use tokio::net::TcpStream;
use tokio::net::tcp::{
    OwnedReadHalf,
    OwnedWriteHalf,
};

use crate::error::Error;

pub type PacketDuplex =
    packet_io::PacketDuplex<AsyncCryptoReader<OwnedReadHalf>, AsyncCryptoWriter<OwnedWriteHalf>>;

pub trait PacketDuplexExt: Sized {
    fn try_from_stream(stream: TcpStream) -> Result<Self, Error>;
    fn enable_encryption(
        &mut self,
        shared_secret: &[u8; 16],
    );
}

impl PacketDuplexExt for PacketDuplex {
    fn try_from_stream(stream: TcpStream) -> Result<Self, Error> {
        stream.set_nodelay(true)?;

        let (read, write) = stream.into_split();
        let reader = AsyncCryptoReader::new(read);
        let writer = AsyncCryptoWriter::new(write);
        Ok(Self::new(reader, writer))
    }

    fn enable_encryption(
        &mut self,
        shared_secret: &[u8; 16],
    ) {
        self.reader
            .get_mut()
            .enable_encryption(shared_secret, shared_secret);
        self.writer
            .get_mut()
            .enable_encryption(shared_secret, shared_secret);
    }
}

pub trait ToPacket: PacketId + Encode + Sized {
    fn to_packet(&self) -> Result<Packet<'_>, Error> {
        let packet_data = to_bytes(self)?;
        Ok(Packet::new_owned(Self::ID, packet_data))
    }
}

impl<T> ToPacket for T where T: PacketId + Encode + Sized {}

pub trait FromPacket: PacketId + Decode {
    fn from_packet(packet: &Packet<'_>) -> Result<Self, Error> {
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
