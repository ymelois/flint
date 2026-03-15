//! Client connection for the proxy.

use std::io::Error as IoError;
use std::net::SocketAddr;

use flint_protocol::PacketCodec;
use flint_protocol::dec::Error as ProtocolDecodeError;
use flint_protocol::enc::Error as ProtocolEncodeError;
use flint_protocol::types::RawPacket;
use futures::SinkExt as _;
use tokio::net::TcpListener;
use tokio::net::tcp::{
    OwnedReadHalf,
    OwnedWriteHalf,
};
use tokio_stream::StreamExt as _;
use tokio_util::codec::{
    FramedRead,
    FramedWrite,
};

/// Error which can occur on the client connection.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Connection error.
    #[error("Connection error: {0}")]
    Connection(IoError),

    /// Stream setting `TCP_NODELAY` error.
    #[error("Stream setting TCP_NODELAY error: {0}")]
    StreamNodelay(IoError),

    /// Protocol decode error.
    #[error("Protocol decode error: {0}")]
    ProtocolDecode(ProtocolDecodeError),

    /// Protocol encode error.
    #[error("Protocol encode error: {0}")]
    ProtocolEncode(ProtocolEncodeError),

    /// Stream closed.
    #[error("Stream closed")]
    StreamClosed,
}

/// A client session connected to the proxy.
pub struct ClientSession {
    /// Framed stream reader.
    framed_stream_read: FramedRead<OwnedReadHalf, PacketCodec>,
    /// Framed stream writer.
    framed_stream_write: FramedWrite<OwnedWriteHalf, PacketCodec>,

    /// Client address.
    pub addr: SocketAddr,
}

/// Specialized listener for `TcpListener`.
pub trait ClientListener {
    /// Client session.
    type Session;

    /// Accepts a new incoming client connection from this listener.
    async fn accept_client(&self) -> Result<Self::Session, Error>;
}

impl ClientListener for TcpListener {
    type Session = ClientSession;

    async fn accept_client(&self) -> Result<Self::Session, Error> {
        let (stream, addr) = self.accept().await.map_err(Error::Connection)?;

        stream.set_nodelay(true).map_err(Error::StreamNodelay)?;

        let (stream_read, stream_write) = stream.into_split();

        let framed_stream_read = FramedRead::new(stream_read, PacketCodec);
        let framed_stream_write = FramedWrite::new(stream_write, PacketCodec);

        Ok(ClientSession {
            framed_stream_read,
            framed_stream_write,
            addr,
        })
    }
}

impl ClientSession {
    /// Reads the next packet from the client stream.
    pub async fn read_packet(&mut self) -> Result<RawPacket, Error> {
        match self.framed_stream_read.next().await {
            Some(res) => res.map_err(Error::ProtocolDecode),
            None => Err(Error::StreamClosed),
        }
    }

    /// Sends a packet to the client stream.
    pub async fn send(
        &mut self,
        packet: RawPacket,
    ) -> Result<(), Error> {
        self.framed_stream_write
            .send(packet)
            .await
            .map_err(Error::ProtocolEncode)
    }
}
