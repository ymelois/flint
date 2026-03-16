//! Framed connection for reading and writing protocol packets.

use std::net::SocketAddr;

use flint_protocol::Direction;
use flint_protocol::codec::PacketCodec;
use flint_protocol::dec::Decode;
use flint_protocol::enc::Encode;
use flint_protocol::types::{
    Packet,
    RawPacket,
    VarInt,
};
use futures::SinkExt as _;
use tokio::net::TcpStream;
use tokio::net::tcp::{
    OwnedReadHalf,
    OwnedWriteHalf,
};
use tokio_stream::StreamExt as _;
use tokio_util::codec::{
    FramedRead,
    FramedWrite,
};

use crate::error::Error;

/// Which side of the proxy this connection faces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Connection between a client and the proxy.
    Client,
    /// Connection between the proxy and a backend server.
    Server,
}

impl Side {
    /// Returns the [`Direction`] for the read half of this connection.
    const fn read_direction(self) -> Direction {
        match self {
            Self::Client => Direction::Serverbound,
            Self::Server => Direction::Clientbound,
        }
    }

    /// Returns the [`Direction`] for the write half of this connection.
    const fn write_direction(self) -> Direction {
        match self {
            Self::Client => Direction::Clientbound,
            Self::Server => Direction::Serverbound,
        }
    }
}

/// A framed TCP connection that reads and writes Minecraft protocol packets.
pub struct Connection {
    /// Framed stream reader.
    reader: FramedRead<OwnedReadHalf, PacketCodec>,
    /// Framed stream writer.
    writer: FramedWrite<OwnedWriteHalf, PacketCodec>,
    /// Remote address of this connection.
    pub addr: SocketAddr,
}

impl Connection {
    /// Creates a new connection from a TCP stream.
    ///
    /// The stream is split into read and write halves, each framed with a
    /// [`PacketCodec`] whose direction is derived from the given [`Side`].
    pub fn new(
        stream: TcpStream,
        addr: SocketAddr,
        side: Side,
    ) -> Self {
        let (read_half, write_half) = stream.into_split();

        let reader = FramedRead::new(read_half, PacketCodec::new(side.read_direction()));
        let writer = FramedWrite::new(write_half, PacketCodec::new(side.write_direction()));

        Self {
            reader,
            writer,
            addr,
        }
    }

    /// Enables zlib compression on both read and write halves.
    pub fn set_compression_threshold(
        &mut self,
        threshold: VarInt,
    ) {
        self.reader
            .decoder_mut()
            .set_compression_threshold(threshold);
        self.writer
            .encoder_mut()
            .set_compression_threshold(threshold);
    }

    /// Reads the next packet from the stream, decoded into `P`.
    ///
    /// # Errors
    ///
    /// Returns an error if decoding fails or the stream is closed.
    pub async fn read<P: Decode>(&mut self) -> Result<Packet<P>, Error> {
        let raw = self.read_raw().await?;
        Ok(Packet::from_raw(raw)?)
    }

    /// Sends a typed packet, encoding it to the wire format.
    ///
    /// # Errors
    ///
    /// Returns an error if encoding fails or the stream is closed.
    pub async fn send<P: Encode>(
        &mut self,
        packet: Packet<P>,
    ) -> Result<(), Error> {
        let raw = packet.into_raw()?;
        self.send_raw(raw).await
    }

    /// Reads the next raw packet from the stream.
    ///
    /// # Errors
    ///
    /// Returns an error if framing fails or the stream is closed.
    pub async fn read_raw(&mut self) -> Result<RawPacket, Error> {
        match self.reader.next().await {
            Some(res) => Ok(res?),
            None => Err(Error::StreamClosed),
        }
    }

    /// Sends a raw packet to the stream.
    ///
    /// # Errors
    ///
    /// Returns an error if framing fails or the stream is closed.
    pub async fn send_raw(
        &mut self,
        packet: RawPacket,
    ) -> Result<(), Error> {
        self.writer.send(packet).await?;
        Ok(())
    }
}
