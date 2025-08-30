use codec::dec::Decode as _;
use data::model::configuration::ClientInformation;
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

pub fn relay_clientbound_packet(
    connection: &mut Connection,
    packet: &Packet,
) -> Result<(), Error> {
    match packet.id {
        // 0x00 cookie_request
        0x00 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x00 cookie_request): {packet:?}");
        }
        // 0x01 custom_payload
        0x01 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x01 custom_payload): {packet:?}");
        }
        // 0x02 disconnect
        0x02 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x02 disconnect): {packet:?}");
            connection.set_stage(ConnectionStage::End);
        }
        // 0x03 finish_configuration
        0x03 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x03 finish_configuration): {packet:?}");
            connection.set_stage(ConnectionStage::Play);
        }
        // 0x04 keep_alive
        0x04 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x04 keep_alive): {packet:?}");
        }
        // 0x05 ping
        0x05 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x05 ping): {packet:?}");
        }
        // 0x06 reset_chat
        0x06 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x06 reset_chat): {packet:?}");
        }
        // 0x07 registry_data
        0x07 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x07 registry_data): {packet:?}");
        }
        // 0x08 resource_pack_pop
        0x08 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x08 resource_pack_pop): {packet:?}");
        }
        // 0x09 resource_pack_push
        0x09 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x09 resource_pack_push): {packet:?}");
        }
        // 0x0A store_cookie
        0x0A => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x0A store_cookie): {packet:?}");
        }
        // 0x0B transfer
        0x0B => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x0B transfer): {packet:?}");
        }
        // 0x0C update_enabled_features
        0x0C => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x0C update_enabled_features): {packet:?}");
        }
        // 0x0D update_tags
        0x0D => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x0D update_tags): {packet:?}");
        }
        // 0x0E select_known_packs
        0x0E => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x0E select_known_packs): {packet:?}");
        }
        // 0x0F custom_report_details
        0x0F => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x0F custom_report_details): {packet:?}");
        }
        // 0x10 server_links
        0x10 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x10 server_links): {packet:?}");
        }
        // 0x11 clear_dialog
        0x11 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x11 clear_dialog): {packet:?}");
        }
        // 0x12 show_dialog
        0x12 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x12 show_dialog): {packet:?}");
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
        // 0x00 client_information
        0x00 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x00 client_information): {packet:?}");

            let client_information = ClientInformation::decode(&mut packet.data.as_ref())?;
            debug!("{client_information:?}");
        }
        // 0x01 cookie_response
        0x01 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x01 cookie_response): {packet:?}");
        }
        // 0x02 custom_payload
        0x02 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x02 custom_payload): {packet:?}");
        }
        // 0x03 finish_configuration
        0x03 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x03 finish_configuration): {packet:?}");
            connection.set_stage(ConnectionStage::Play);
        }
        // 0x04 keep_alive
        0x04 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x04 keep_alive): {packet:?}");
        }
        // 0x05 pong
        0x05 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x05 pong): {packet:?}");
        }
        // 0x06 resource_pack
        0x06 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x06 resource_pack): {packet:?}");
        }
        // 0x07 select_known_packs
        0x07 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x07 select_known_packs): {packet:?}");
        }
        // 0x08 custom_click_action
        0x08 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x08 custom_click_action): {packet:?}");
        }
        _ => return Err(Error::UnknownPacketId(packet.id)),
    }

    Ok(())
}
