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
use protocol::configuration::ServerboundClientInformation;

use crate::state::{
    ConnectionStage,
    SharedConnectionState,
};

pub fn relay_clientbound_packet(
    client_stream: &mut FramedStream,
    _server_stream: &mut FramedStream,
    state: &SharedConnectionState,
    packet: &Packet,
) -> Result<()> {
    match packet.id {
        // 0x00 cookie_request
        0x00 => {
            trace!("Clientbound (0x00 cookie_request): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x01 custom_payload
        0x01 => {
            trace!("Clientbound (0x01 custom_payload): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x02 disconnect
        0x02 => {
            trace!("Clientbound (0x02 disconnect): {packet:?}");
            client_stream.write_packet(packet)?;
            state.set_stage(ConnectionStage::End);
        }
        // 0x03 finish_configuration
        0x03 => {
            trace!("Clientbound (0x03 finish_configuration): {packet:?}");
            client_stream.write_packet(packet)?;
            state.set_stage(ConnectionStage::Play);
        }
        // 0x04 keep_alive
        0x04 => {
            trace!("Clientbound (0x04 keep_alive): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x05 ping
        0x05 => {
            trace!("Clientbound (0x05 ping): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x06 reset_chat
        0x06 => {
            trace!("Clientbound (0x06 reset_chat): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x07 registry_data
        0x07 => {
            trace!("Clientbound (0x07 registry_data): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x08 resource_pack_pop
        0x08 => {
            trace!("Clientbound (0x08 resource_pack_pop): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x09 resource_pack_push
        0x09 => {
            trace!("Clientbound (0x09 resource_pack_push): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x0A store_cookie
        0x0A => {
            trace!("Clientbound (0x0A store_cookie): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x0B transfer
        0x0B => {
            trace!("Clientbound (0x0B transfer): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x0C update_enabled_features
        0x0C => {
            trace!("Clientbound (0x0C update_enabled_features): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x0D update_tags
        0x0D => {
            trace!("Clientbound (0x0D update_tags): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x0E select_known_packs
        0x0E => {
            trace!("Clientbound (0x0E select_known_packs): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x0F custom_report_details
        0x0F => {
            trace!("Clientbound (0x0F custom_report_details): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x10 server_links
        0x10 => {
            trace!("Clientbound (0x10 server_links): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x11 clear_dialog
        0x11 => {
            trace!("Clientbound (0x11 clear_dialog): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x12 show_dialog
        0x12 => {
            trace!("Clientbound (0x12 show_dialog): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        _ => return Err(anyhow!("Unknown packet id: {}", packet.id)),
    }

    Ok(())
}

pub fn relay_serverbound_packet(
    _client_stream: &mut FramedStream,
    server_stream: &mut FramedStream,
    state: &SharedConnectionState,
    packet: &Packet,
) -> Result<()> {
    match packet.id {
        // 0x00 client_information
        0x00 => {
            trace!("Serverbound (0x00 client_information): {packet:?}");
            server_stream.write_packet(packet)?;

            let client_information = ServerboundClientInformation::try_from(packet)?;
            debug!("{client_information:?}");
        }
        // 0x01 cookie_response
        0x01 => {
            trace!("Serverbound (0x01 cookie_response): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x02 custom_payload
        0x02 => {
            trace!("Serverbound (0x02 custom_payload): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x03 finish_configuration
        0x03 => {
            trace!("Serverbound (0x03 finish_configuration): {packet:?}");
            server_stream.write_packet(packet)?;
            state.set_stage(ConnectionStage::Play);
        }
        // 0x04 keep_alive
        0x04 => {
            trace!("Serverbound (0x04 keep_alive): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x05 pong
        0x05 => {
            trace!("Serverbound (0x05 pong): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x06 resource_pack
        0x06 => {
            trace!("Serverbound (0x06 resource_pack): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x07 select_known_packs
        0x07 => {
            trace!("Serverbound (0x07 select_known_packs): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x08 custom_click_action
        0x08 => {
            trace!("Serverbound (0x08 custom_click_action): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        _ => return Err(anyhow!("Unknown packet id: {}", packet.id)),
    }

    Ok(())
}
