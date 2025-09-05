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
use protocol::status::ClientboundStatusResponse;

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
        // 0x00 status_response
        0x00 => {
            trace!("Clientbound (0x00 status_response): {packet:?}");
            let mut status_response = ClientboundStatusResponse::try_from(packet)?;
            debug!(
                "StatusResponse {{ response: {} }}",
                status_response.response
            );

            if status_response.response["description"].is_null() {
                status_response.response["description"] = json::object! {
                    text: "proxied by minecraft-rs 🦀",
                    color: "#d34516",
                };
            } else if let Some(description) = status_response.response["description"].as_str() {
                status_response.response["description"] = json::object! {
                    text: description,
                    extra: [
                        {
                            text: "\nproxied by minecraft-rs 🦀",
                            color: "#d34516",
                        }
                    ]
                };
            } else if status_response.response["description"].is_object() {
                if status_response.response["description"]["extra"].is_null() {
                    status_response.response["description"]["extra"] = json::array![
                        {
                            text: "\nproxied by minecraft-rs 🦀",
                            color: "#d34516",
                        }
                    ];
                } else if status_response.response["description"]["extra"].is_array() {
                    _ = status_response.response["description"]["extra"].push(json::object! {
                        text: "\nproxied by minecraft-rs 🦀",
                        color: "#d34516",
                    });
                }
            }

            let packet = Packet::from(&status_response);
            client_stream.write_packet(&packet)?;
        }
        // 0x01 pong_response
        0x01 => {
            client_stream.write_packet(packet)?;
            trace!("Clientbound (0x01 pong_response): {packet:?}");
            state.set_stage(ConnectionStage::End);
        }
        _ => return Err(anyhow!("Unknown packet id: {}", packet.id)),
    }

    Ok(())
}

pub fn relay_serverbound_packet(
    _client_stream: &mut FramedStream,
    server_stream: &mut FramedStream,
    _state: &SharedConnectionState,
    packet: &Packet,
) -> Result<()> {
    match packet.id {
        // 0x00 status_request
        0x00 => {
            trace!("Serverbound (0x00 status_request): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x01 ping_request
        0x01 => {
            trace!("Serverbound (0x01 ping_request): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        _ => return Err(anyhow!("Unknown packet id: {}", packet.id)),
    }

    Ok(())
}
