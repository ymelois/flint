use data::packet::Packet;
use log::trace;

use crate::connection::{
    Connection,
    ConnectionStage,
};
use crate::error::Error;

pub fn relay_clientbound_packet(
    connection: &mut Connection,
    packet: &Packet,
) -> Result<(), Error> {
    match packet.id {
        // 0x00 status_response
        0x00 => {
            trace!("Clientbound (0x00 status_response): {packet:?}");
            let packet = crate::utils::inject_status_description_message(packet)?;
            connection.write_client(&packet)?;
        }
        // 0x01 pong_response
        0x01 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x01 pong_response): {packet:?}");
            connection.set_stage(ConnectionStage::End);
        }
        _ => return Err(Error::UnknownPacketId(packet.id)),
    }

    Ok(())
}

pub fn relay_serverbound_packet(
    connection: &mut Connection,
    packet: &Packet,
) -> Result<(), Error> {
    match packet.id {
        // 0x00 status_request
        0x00 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x00 status_request): {packet:?}");
        }
        // 0x01 ping_request
        0x01 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x01 ping_request): {packet:?}");
        }
        _ => return Err(Error::UnknownPacketId(packet.id)),
    }

    Ok(())
}
