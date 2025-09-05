use anyhow::{
    Result,
    anyhow,
};
use framed_transport::FramedStream;
use log::{
    debug,
    trace,
};
use packet::Packet;
use protocol::handshake::{
    Intent,
    ServerboundHandshake,
};

use crate::state::{
    ConnectionStage,
    SharedConnectionState,
};

pub fn relay_serverbound_packet(
    _client_stream: &mut FramedStream,
    server_stream: &mut FramedStream,
    state: &SharedConnectionState,
    packet: &Packet,
) -> Result<()> {
    match packet.id {
        // 0x00 intention
        0x00 => {
            trace!("Serverbound (0x00 intention): {packet:?}");
            let mut handshake = ServerboundHandshake::try_from(packet)?;
            debug!("{handshake:?}");

            handshake.server_address = String::from(state.server_host().as_ref());
            handshake.server_port = state.server_port();

            let packet = Packet::from(&handshake);
            server_stream.write_packet(&packet)?;

            match handshake.intent {
                Intent::Status => {
                    state.set_stage(ConnectionStage::Status);
                }
                Intent::Login => {
                    state.set_stage(ConnectionStage::Login);
                }
                Intent::Transfer => {
                    // after a transfer command from the Configuration or Play state, we
                    // should recieve a handshake with
                    // the Transfer intent, and then a login packet
                    state.set_stage(ConnectionStage::Login);
                }
            }
        }
        _ => return Err(anyhow!("Unknown packet id: {}", packet.id)),
    }

    Ok(())
}
