use codec::dec::Decode as _;
use codec::enc::Encode as _;
use data::model::handshake::{
    Handshake,
    Intent,
};
use data::packet::Packet;
use log::{
    debug,
    trace,
};

use crate::connection::{
    Connection,
    ConnectionStage,
};
use crate::error::Error;

pub fn relay_serverbound_packet(
    connection: &mut Connection,
    packet: &Packet,
) -> Result<(), Error> {
    match packet.id {
        // 0x00 intention
        0x00 => {
            trace!("Serverbound (0x00 intention): {packet:?}");
            let mut handshake = Handshake::decode(&mut packet.data.as_ref())?;
            debug!("{handshake:?}");

            handshake.server_address = String::from(connection.server_host());
            handshake.server_port = connection.server_port();

            let mut data_buf = Vec::new();
            handshake.encode(&mut data_buf)?;

            let packet = Packet::new(packet.id, &data_buf);
            connection.write_server(&packet)?;

            match handshake.intent {
                Intent::Status => {
                    connection.set_stage(ConnectionStage::Status);
                }
                Intent::Login => {
                    connection.set_stage(ConnectionStage::Login);
                }
                Intent::Transfer => {
                    // after a transfer command from the Configuration or Play state, we
                    // should recieve a handshake with
                    // the Transfer intent, and then a login packet
                    connection.set_stage(ConnectionStage::Login);
                }
            }
        }
        _ => return Err(Error::UnknownPacketId(packet.id)),
    }

    Ok(())
}
