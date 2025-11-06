use anyhow::{
    Ok,
    Result,
    anyhow,
};
use framed_transport::FramedStream;
use log::{
    debug,
    trace,
};
use packet::Packet;
use protocol::login::{
    ClientboundHello,
    ClientboundLoginCompression,
    ClientboundLoginDisconnect,
    ClientboundLoginFinished,
    ServerboundHello,
    ServerboundKey,
};

use crate::state::{
    ConnectionStage,
    SharedConnectionState,
};

pub fn relay_clientbound_packet(
    client_stream: &mut FramedStream,
    server_stream: &mut FramedStream,
    state: &SharedConnectionState,
    packet: &Packet,
) -> Result<()> {
    match packet.id {
        // 0x00 login_disconnect
        0x00 => {
            trace!("Clientbound (0x00 login_disconnect): {packet:?}");
            client_stream.write_packet(packet)?;
            state.set_stage(ConnectionStage::End);
        }
        // 0x01 hello
        0x01 => {
            trace!("Clientbound (0x01 hello): {packet:?}");

            let hello = ClientboundHello::try_from(packet)?;
            debug!("{hello:?}");

            // Proxy-ing encrypted packets is not feasible
            // We send a login_disconnect packet instead

            let login_disconnect = ClientboundLoginDisconnect {
                reason: json::object! {
                    text: "server.properties online-mode should be set to false",
                    color: "red",
                },
            };
            debug!("{login_disconnect:?}");

            let packet = Packet::from(&login_disconnect);
            client_stream.write_packet(&packet)?;

            state.set_stage(ConnectionStage::End);
        }
        // 0x02 login_finished
        0x02 => {
            trace!("Clientbound (0x02 login_finished): {packet:?}");

            let mut login_finished = ClientboundLoginFinished::try_from(packet)?;
            debug!("{login_finished:?}");

            state.with_player_data(|player_data| {
                login_finished.uuid = player_data.online_uuid;
                login_finished
                    .properties
                    .append(&mut player_data.properties.clone());
            });

            let packet = Packet::from(&login_finished);
            client_stream.write_packet(&packet)?;
        }
        // 0x03 login_compression
        0x03 => {
            trace!("Clientbound (0x03 login_compression): {packet:?}");
            client_stream.write_packet(packet)?;

            let login_compression = ClientboundLoginCompression::try_from(packet)?;
            debug!("{login_compression:?}");

            if login_compression.size >= 0 {
                #[allow(clippy::cast_sign_loss, reason = "We checked size is >= 0")]
                let compression_threshold = login_compression.size as usize;
                client_stream.enable_compression(compression_threshold);
                server_stream.enable_compression(compression_threshold);
            } else {
                client_stream.disable_compression();
                server_stream.disable_compression();
            }
        }
        // 0x04 custom_query
        0x04 => {
            trace!("Clientbound (0x04 custom_query): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        // 0x05 cookie_request
        0x05 => {
            trace!("Clientbound (0x05 cookie_request): {packet:?}");
            client_stream.write_packet(packet)?;
        }
        _ => return Err(anyhow!("Unknown packet id: {}", packet.id)),
    }

    Ok(())
}

pub fn relay_serverbound_packet(
    client_stream: &mut FramedStream,
    server_stream: &mut FramedStream,
    state: &SharedConnectionState,
    packet: &Packet,
) -> Result<()> {
    match packet.id {
        // 0x00 hello
        0x00 => {
            trace!("Serverbound (0x00 hello): {packet:?}");

            let hello = ServerboundHello::try_from(packet)?;
            debug!("{hello:?}");

            let rsa = state.key_exchange();
            let verify_token = state.verify_token();

            let client_hello = ClientboundHello {
                server_id: String::new(),
                public_key: rsa.public_key_der().to_vec(),
                verify_token: verify_token.to_vec(),
                should_authenticate: true,
            };
            debug!("{client_hello:?}");

            client_stream.write_packet(&Packet::from(&client_hello))?;

            let next_packet = super::wait_packet(client_stream)?;
            let key = ServerboundKey::try_from(&next_packet)?;
            debug!("{key:?}");

            let decrypted_shared_secret: [u8; 16] = rsa.decrypt_pkcs1v15(&key.shared_secret)?;
            let decrypted_verify_token: [u8; 4] = rsa.decrypt_pkcs1v15(&key.verify_token)?;

            if decrypted_verify_token != verify_token {
                return Err(anyhow!("verify token mismatch"));
            }

            client_stream.enable_encryption(&decrypted_shared_secret, &decrypted_shared_secret);

            let server_id_hash =
                crate::util::calc_server_id_hash(&decrypted_shared_secret, rsa.public_key_der());
            let response = crate::util::verify_session(&hello.name, server_id_hash)?;
            let textures_property = crate::util::property::get_texture_property(response)?;

            state.init_player_data(hello.name, hello.uuid, vec![textures_property]);

            // Forward the original hello to the server last, after client-side
            // encryption has been established.
            server_stream.write_packet(packet)?;
        }
        // 0x01 key
        0x01 => {
            // Normally consumed in the 0x00 path to avoid races; ignore if it
            // appears here (do not forward).
            trace!("Serverbound (0x01 key) ignored: {packet:?}");
        }
        // 0x02 custom_query_answer
        0x02 => {
            trace!("Serverbound (0x02 custom_query_answer): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        // 0x03 login_acknowledged
        0x03 => {
            trace!("Serverbound (0x03 login_acknowledged): {packet:?}");
            server_stream.write_packet(packet)?;
            state.set_stage(ConnectionStage::Configuration);
        }
        // 0x04 cookie_response
        0x04 => {
            trace!("Serverbound (0x04 cookie_response): {packet:?}");
            server_stream.write_packet(packet)?;
        }
        _ => return Err(anyhow!("Unknown packet id: {}", packet.id)),
    }

    Ok(())
}
