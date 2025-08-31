use codec::dec::Decode as _;
use codec::enc::Encode as _;
use data::model::status::StatusResponse;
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
        // 0x00 status_response
        0x00 => {
            trace!("Clientbound (0x00 status_response): {packet:?}");
            let mut status_response = StatusResponse::decode(&mut packet.data.as_ref())?;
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

            let mut data_buf = Vec::new();
            status_response.encode(&mut data_buf)?;

            let packet = Packet::new(packet.id, &data_buf);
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
