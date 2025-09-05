pub mod configuration;
pub mod handshake;
pub mod login;
pub mod play;
pub mod status;

use anyhow::Result;
use framed_transport::FramedStream;
use framed_transport::error::TransportError;
use log::trace;
use packet::Packet;

fn wait_packet(stream: &mut FramedStream) -> Result<Packet> {
    loop {
        match stream.read_packet() {
            Err(TransportError::Timeout) => {
                trace!("Timeout while reading packet");
            }
            Err(err) => break Err(err.into()),
            Ok(packet) => break Ok(packet),
        }
    }
}
