use codec::dec::Decode as _;
use codec::enc::Encode as _;
use data::model::login::{
    clientbound,
    serverbound,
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

pub fn relay_clientbound_packet(
    connection: &mut Connection,
    packet: &Packet,
) -> Result<(), Error> {
    match packet.id {
        // 0x00 login_disconnect
        0x00 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x00 login_disconnect): {packet:?}");
            connection.set_stage(ConnectionStage::End);
        }
        // 0x01 hello
        0x01 => {
            trace!("Clientbound (0x01 hello): {packet:?}");

            // Proxy-ing encrypted packets is not feasible
            // We send a login_disconnect packet instead

            let login_disconnect = clientbound::LoginDisconnect {
                reason: json::object! {
                    text: "server.properties online-mode should be set to false",
                    color: "red",
                },
            };

            let mut data_buf = Vec::new();
            login_disconnect.encode(&mut data_buf)?;

            let packet = Packet::new(0x00, &data_buf);
            connection.write_client(&packet)?;

            connection.set_stage(ConnectionStage::End);
        }
        // 0x02 login_finished
        0x02 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x02 login_finished): {packet:?}");
        }
        // 0x03 login_compression
        0x03 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x03 login_compression): {packet:?}");

            let login_compression =
                clientbound::LoginCompression::decode(&mut packet.data.as_ref())?;

            connection.set_packet_min_compression(login_compression.size);
        }
        // 0x04 custom_query
        0x04 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x04 custom_query): {packet:?}");
        }
        // 0x05 cookie_request
        0x05 => {
            connection.write_client(packet)?;
            trace!("Clientbound (0x05 cookie_request): {packet:?}");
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
        // 0x00 hello
        0x00 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x00 hello): {packet:?}");

            let hello = serverbound::Hello::decode(&mut packet.data.as_ref())?;
            debug!("{hello:?}");
        }
        // 0x01 key
        0x01 => {
            trace!("Serverbound (0x01 key): {packet:?}");

            // TODO: implement client-side packet encryption
            connection.set_stage(ConnectionStage::End);
        }
        // 0x02 custom_query_answer
        0x02 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x02 custom_query_answer): {packet:?}");
        }
        // 0x03 login_acknowledged
        0x03 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x03 login_acknowledged): {packet:?}");
            connection.set_stage(ConnectionStage::Configuration);
        }
        // 0x04 cookie_response
        0x04 => {
            connection.write_server(packet)?;
            trace!("Serverbound (0x04 cookie_response): {packet:?}");
        }
        _ => return Err(Error::UnknownPacketId(packet.id)),
    }

    Ok(())
}
