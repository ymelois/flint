use anyhow::{
    Result,
    anyhow,
};
use framed_transport::FramedStream;
use key_exchange::KeyExchange;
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
use protocol::types::{
    Property,
    Uuid,
};
use reqwest::StatusCode;
use sha1::{
    Digest as _,
    Sha1,
};

use crate::stage::wait_packet;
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
            let verify_token = rsa.generate_verify_token();

            let client_hello = ClientboundHello {
                server_id: String::new(),
                public_key: state.key_exchange().public_key_der().to_vec(),
                verify_token: verify_token.to_vec(),
                should_authenticate: true,
            };
            debug!("{client_hello:?}");

            client_stream.write_packet(&Packet::from(&client_hello))?;

            let next_packet = wait_packet(client_stream)?;
            let key = ServerboundKey::try_from(&next_packet)?;
            debug!("{key:?}");

            let decrypted_shared_secret: [u8; 16] = decrypt_pkcs1v15(&rsa, &key.shared_secret)?;
            let decrypted_verify_token: [u8; 4] = decrypt_pkcs1v15(&rsa, &key.verify_token)?;

            if decrypted_verify_token != verify_token {
                return Err(anyhow!("verify token mismatch"));
            }

            client_stream.enable_encryption(&decrypted_shared_secret, &decrypted_shared_secret);

            let textures_property = verify_session_and_get_texture_property(
                &hello.name,
                &decrypted_shared_secret,
                state.key_exchange().public_key_der(),
            )?;

            let offline_uuid = offline_uuid(hello.name.as_bytes());
            state.init_player_data(hello.name, hello.uuid, offline_uuid, vec![
                textures_property,
            ]);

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

fn decrypt_pkcs1v15<const N: usize>(
    rsa: &KeyExchange,
    ciphertext: &[u8],
) -> Result<[u8; N]> {
    rsa.decrypt_pkcs1v15(ciphertext)?
        .try_into()
        .map_err(|_| anyhow!("length mismatch"))
}

/// Verify the client with Mojang's session server and return the player's
/// texture property.
fn verify_session_and_get_texture_property(
    username: &str,
    shared_secret: &[u8; 16],
    public_key_der: &[u8],
) -> Result<Property> {
    let mut hasher = Sha1::new();
    hasher.update(b"");
    hasher.update(shared_secret);
    hasher.update(public_key_der);
    let hash = hasher.finalize();
    let server_id_hash = notchian_digest(&hash);

    let url = "https://sessionserver.mojang.com/session/minecraft/hasJoined";
    let response = reqwest::blocking::get(format!(
        "{url}?username={username}&serverId={server_id_hash}",
    ))?;
    if response.status() != StatusCode::OK {
        return Err(anyhow!("session server error: {}", response.status()));
    }
    let bytes = response.bytes()?;
    let raw_json = str::from_utf8(&bytes)?;
    let json = json::parse(raw_json)?;

    let textures_property = Property {
        name: json["properties"][0]["name"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
        value: json["properties"][0]["value"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
        signature: Some(
            json["properties"][0]["signature"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
        ),
    };

    Ok(textures_property)
}

fn notchian_digest(hash: &[u8]) -> String {
    let mut hash = hash.to_vec();

    let negative = hash[0] & 0b1000_0000 != 0;

    let mut digest = String::with_capacity(hash.len() + usize::from(negative));

    if negative {
        digest.push('-');
        two_complement(&mut hash);
    }

    digest.extend(
        hash
            .into_iter()
            // split into hex digits
            .flat_map(|x| [x >> 4, x & 0xF])
            // skip leading zeros
            .skip_while(|&x| x == 0)
            // convert to hex characters
            .map(|x| char::from_digit(u32::from(x), 16).expect("x is valid hex")),
    );

    digest
}

fn two_complement(bytes: &mut [u8]) {
    let mut carry = true;
    for byte in bytes.iter_mut().rev() {
        (*byte, carry) = (!*byte).overflowing_add(u8::from(carry));
    }
}

fn offline_uuid(name: &[u8]) -> Uuid {
    let input = [b"OfflinePlayer:", name].concat();

    let mut bytes: [u8; 16] = md5::compute(input).0;

    bytes[6] = (bytes[6] & 0x0F) | 0x30; // version 3
    bytes[8] = (bytes[8] & 0x3F) | 0x80; // variant RFC 4122

    Uuid(u128::from_be_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calc_hash(name: &[u8]) -> String {
        let mut hasher = Sha1::new();
        hasher.update(name);
        let hash = hasher.finalize();
        notchian_digest(&hash)
    }

    #[test]
    fn calc_hashes() {
        assert_eq!(
            "4ed1f46bbe04bc756bcb17c0c7ce3e4632f06a48",
            calc_hash(b"Notch")
        );
        assert_eq!(
            "-7c9d5b0044c130109a5d7b5fb5c317c02b4e28c1",
            calc_hash(b"jeb_")
        );
        assert_eq!(
            "88e16a1019277b15d58faf0541e11910eb756f6",
            calc_hash(b"simon")
        );
    }

    #[test]
    fn calc_offline_uuid() {
        assert_eq!(
            "b50ad385-829d-3141-a216-7e7d7539ba7f",
            offline_uuid(b"Notch").to_string()
        );
        assert_eq!(
            "a762f560-4fce-3236-812a-b80efff0b62b",
            offline_uuid(b"jeb_").to_string()
        );
        assert_eq!(
            "cb9d2864-e6f3-3f0e-bd00-04b6b9b3248f",
            offline_uuid(b"simon").to_string()
        );
    }
}
