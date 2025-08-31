use codec::dec::Decode as _;
use codec::enc::{
    Encode as _,
    EncodeErrorContext as _,
};
use data::packet::Packet;
use json::JsonValue;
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
            let packet = inject_status_description_message(packet)?;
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

fn inject_status_description_message(packet: &Packet) -> Result<Packet, Error> {
    let mut json_response = JsonValue::decode(&mut packet.data.as_ref())?;
    debug!("Recieved Status response: {json_response}");

    if json_response["description"].is_null() {
        json_response["description"] = json::object! {
            text: "proxied by minecraft-rs 🦀",
            color: "#d34516",
        };
    } else if let Some(description) = json_response["description"].as_str() {
        json_response["description"] = json::object! {
            text: description,
            extra: [
                {
                    text: "\nproxied by minecraft-rs 🦀",
                    color: "#d34516",
                }
            ]
        };
    } else if json_response["description"].is_object() {
        if json_response["description"]["extra"].is_null() {
            json_response["description"]["extra"] = json::array![
                {
                    text: "\nproxied by minecraft-rs 🦀",
                    color: "#d34516",
                }
            ];
        } else if json_response["description"]["extra"].is_array() {
            _ = json_response["description"]["extra"].push(json::object! {
                text: "\nproxied by minecraft-rs 🦀",
                color: "#d34516",
            });
        }
    }

    let mut data = Vec::new();
    json_response
        .encode(&mut data)
        .err_context("Failed to encode status response")?;

    let packet = Packet::new(packet.id, &data);

    Ok(packet)
}
