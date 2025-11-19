use protocol::login::{
    ClientboundHello,
    CookieRequest,
    CookieResponse,
    CustomQuery,
    CustomQueryAnswer,
    Key,
    LoginAcknowledged,
    LoginCompression,
    LoginDisconnect,
    LoginFinished,
    ServerboundHello,
};
use protocol::types::TextComponent;
use tracing::debug;

use crate::PacketConnectionExt as _;
use crate::context::{
    ConnectionContext,
    ConnectionStage,
    PlayerContext,
    ProxyContext,
};
use crate::error::{
    Error,
    Result,
};
use crate::packet::{
    FromPacket as _,
    Packet,
    PacketId as _,
    ToPacket as _,
};
use crate::util::{
    calc_offline_uuid,
    calc_server_id_hash,
    verify_session,
};

impl_packet!(LoginDisconnect[ID = 0x00]);
impl_packet!(ClientboundHello[ID = 0x01]);
impl_packet!(LoginFinished[ID = 0x02]);
impl_packet!(LoginCompression[ID = 0x03]);
impl_packet!(CustomQuery[ID = 0x04]);
impl_packet!(CookieRequest[ID = 0x05]);

pub async fn handle_clientbound_packet(
    _proxy_context: &ProxyContext,
    conn_context: ConnectionContext<'_>,
    player_context: &mut PlayerContext,
    packet: &Packet<'static>,
) -> Result<()> {
    match packet.id() {
        LoginDisconnect::ID => {
            let login_disconnect = LoginDisconnect::from_packet(packet)?;
            debug!("Received: {login_disconnect:?}");

            conn_context.client.write_packet(packet).await?;
        }
        ClientboundHello::ID => {
            let hello = ClientboundHello::from_packet(packet)?;
            debug!("Received: {hello:?}");

            // Proxy-ing encrypted packets is not feasible
            // We send a login_disconnect packet instead

            let login_disconnect = LoginDisconnect {
                reason: TextComponent {
                    text: "server.properties online-mode should be set to false".to_owned(),
                    color: Some("red".to_owned()),
                    extra: None,
                },
            };
            debug!("Sending: {login_disconnect:?}");

            conn_context
                .client
                .write_packet(login_disconnect.to_packet())
                .await?;
        }
        LoginFinished::ID => {
            let mut login_finished = LoginFinished::from_packet(packet)?;
            debug!("Received: {login_finished:?}");

            login_finished.uuid = player_context.online_uuid()?;
            login_finished
                .properties
                .extend_from_slice(player_context.properties()?);
            debug!("Sending: {login_finished:?}");

            conn_context
                .client
                .write_packet(login_finished.to_packet())
                .await?;
        }
        LoginCompression::ID => {
            let login_compression = LoginCompression::from_packet(packet)?;
            debug!("Received: {login_compression:?}");

            let threshold = login_compression.size.cast_unsigned() as usize;

            conn_context.client.write_packet(packet).await?;

            if threshold == 0 {
                conn_context.client.unset_compression();
                conn_context.server.unset_compression();
            } else {
                conn_context.client.set_compression(threshold);
                conn_context.server.set_compression(threshold);
            }
        }
        CustomQuery::ID => {
            let custom_query = CustomQuery::from_packet(packet)?;
            debug!("Received: {custom_query:?}");

            conn_context.client.write_packet(packet).await?;
        }
        CookieRequest::ID => {
            let cookie_request = CookieRequest::from_packet(packet)?;
            debug!("Received: {cookie_request:?}");

            conn_context.client.write_packet(packet).await?;
        }
        _ => {
            return Err(Error::InvalidPacket {
                id: packet.id(),
            });
        }
    }
    Ok(())
}

impl_packet!(ServerboundHello[ID = 0x00]);
impl_packet!(Key[ID = 0x01]);
impl_packet!(CustomQueryAnswer[ID = 0x02]);
impl_packet!(LoginAcknowledged[ID = 0x03]);
impl_packet!(CookieResponse[ID = 0x04]);

pub async fn handle_serverbound_packet(
    proxy_context: &ProxyContext,
    conn_context: ConnectionContext<'_>,
    player_context: &mut PlayerContext,
    packet: &Packet<'static>,
) -> Result<()> {
    match packet.id() {
        ServerboundHello::ID => {
            let mut serverbound_hello = ServerboundHello::from_packet(packet)?;
            debug!("Received: {serverbound_hello:?}");

            let rsa = &proxy_context.rsa;
            let verify_token = &proxy_context.verify_token;

            let clientbound_hello = ClientboundHello {
                server_id: String::new(),
                public_key: rsa.public_key_der().to_vec(),
                verify_token: verify_token.to_vec(),
                should_authenticate: true,
            };
            debug!("Sending: {clientbound_hello:?}");

            conn_context
                .client
                .write_packet(clientbound_hello.to_packet())
                .await?;

            let (next_packet, _) = conn_context.client.read_packet().await?;
            let key = Key::from_packet(&next_packet)?;
            debug!("Received: {key:?}");

            let decrypted_shared_secret: [u8; 16] = rsa.decrypt_pkcs1v15(&key.shared_secret)?;
            let decrypted_verify_key: [u8; 4] = rsa.decrypt_pkcs1v15(&key.verify_token)?;

            if &decrypted_verify_key != verify_token {
                return Err(Error::VerifyTokenMismatch {
                    got: decrypted_verify_key,
                    expected: *verify_token,
                });
            }

            conn_context
                .client
                .enable_encryption(&decrypted_shared_secret);

            let server_id_hash =
                calc_server_id_hash(&decrypted_shared_secret, rsa.public_key_der());
            let payload = verify_session(&serverbound_hello.name, server_id_hash).await?;

            let offline_uuid = calc_offline_uuid(&serverbound_hello.name);

            player_context.name = Some(payload.name);
            player_context.online_uuid = Some(payload.id);
            player_context.offline_uuid = Some(offline_uuid);
            player_context.properties = Some(payload.properties);

            serverbound_hello.uuid = offline_uuid;
            debug!("Sending: {serverbound_hello:?}");

            conn_context
                .server
                .write_packet(serverbound_hello.to_packet())
                .await?;
        }
        Key::ID => {
            // Consumed in the serverbound_hello path to enable packet encryption between
            // the proxy and the client without the server noticing.
            //
            // We should never get here by normal means.
            return Err(Error::InvalidPacket {
                id: packet.id(),
            });
        }
        CustomQueryAnswer::ID => {
            let custom_query_answer = CustomQueryAnswer::from_packet(packet)?;
            debug!("Received: {custom_query_answer:?}");
            conn_context.server.write_packet(packet).await?;
        }
        LoginAcknowledged::ID => {
            let login_acknowledged = LoginAcknowledged::from_packet(packet)?;
            debug!("Received: {login_acknowledged:?}");

            conn_context.server.write_packet(packet).await?;

            *conn_context.stage = ConnectionStage::Configuration;
        }
        CookieResponse::ID => {
            let cookie_response = CookieResponse::from_packet(packet)?;
            debug!("Received: {cookie_response:?}");

            conn_context.server.write_packet(packet).await?;
        }
        _ => {
            return Err(Error::InvalidPacket {
                id: packet.id(),
            });
        }
    }

    Ok(())
}

// pub fn relay_clientbound_packet(
//     client_stream: &mut FramedStream,
//     server_stream: &mut FramedStream,
//     state: &SharedConnectionState,
//     packet: &Packet,
// ) -> Result<()> {
//     match packet.id {
//         // 0x00 login_disconnect
//         0x00 => {
//             trace!("Clientbound (0x00 login_disconnect): {packet:?}");
//             client_stream.write_packet(packet)?;
//             state.set_stage(ConnectionStage::End);
//         }
//         // 0x01 hello
//         0x01 => {
//             trace!("Clientbound (0x01 hello): {packet:?}");

//             let hello = ClientboundHello::try_from(packet)?;
//             debug!("{hello:?}");

//             // Proxy-ing encrypted packets is not feasible
//             // We send a login_disconnect packet instead

//             let login_disconnect = ClientboundLoginDisconnect {
//                 reason: json::object! {
//                     text: "server.properties online-mode should be set to
// false",                     color: "red",
//                 },
//             };
//             debug!("{login_disconnect:?}");

//             let packet = Packet::from(&login_disconnect);
//             client_stream.write_packet(&packet)?;

//             state.set_stage(ConnectionStage::End);
//         }
//         // 0x02 login_finished
//         0x02 => {
//             trace!("Clientbound (0x02 login_finished): {packet:?}");

//             let mut login_finished =
// ClientboundLoginFinished::try_from(packet)?;
// debug!("{login_finished:?}");

//             state.with_player_data(|player_data| {
//                 login_finished.uuid = player_data.online_uuid;
//                 login_finished
//                     .properties
//                     .append(&mut player_data.properties.clone());
//             });

//             let packet = Packet::from(&login_finished);
//             client_stream.write_packet(&packet)?;
//         }
//         // 0x03 login_compression
//         0x03 => {
//             trace!("Clientbound (0x03 login_compression): {packet:?}");
//             client_stream.write_packet(packet)?;

//             let login_compression =
// ClientboundLoginCompression::try_from(packet)?;
// debug!("{login_compression:?}");

//             if login_compression.size >= 0 {
//                 #[allow(clippy::cast_sign_loss, reason = "We checked size is
// >= 0")]                 let compression_threshold = login_compression.size as
// usize;
// client_stream.enable_compression(compression_threshold);
// server_stream.enable_compression(compression_threshold);             } else {
//                 client_stream.disable_compression();
//                 server_stream.disable_compression();
//             }
//         }
//         // 0x04 custom_query
//         0x04 => {
//             trace!("Clientbound (0x04 custom_query): {packet:?}");
//             client_stream.write_packet(packet)?;
//         }
//         // 0x05 cookie_request
//         0x05 => {
//             trace!("Clientbound (0x05 cookie_request): {packet:?}");
//             client_stream.write_packet(packet)?;
//         }
//         _ => return Err(anyhow!("Unknown packet id: {}", packet.id)),
//     }

//     Ok(())
// }

// pub fn relay_serverbound_packet(
//     client_stream: &mut FramedStream,
//     server_stream: &mut FramedStream,
//     state: &SharedConnectionState,
//     packet: &Packet,
// ) -> Result<()> {
//     match packet.id {
//         // 0x00 hello
//         0x00 => {
//             trace!("Serverbound (0x00 hello): {packet:?}");

//             let hello = ServerboundHello::try_from(packet)?;
//             debug!("{hello:?}");

//             let rsa = state.key_exchange();
//             let verify_token = state.verify_token();

//             let client_hello = ClientboundHello {
//                 server_id: String::new(),
//                 public_key: rsa.public_key_der().to_vec(),
//                 verify_token: verify_token.to_vec(),
//                 should_authenticate: true,
//             };
//             debug!("{client_hello:?}");

//             client_stream.write_packet(&Packet::from(&client_hello))?;

//             let next_packet = super::wait_packet(client_stream)?;
//             let key = ServerboundKey::try_from(&next_packet)?;
//             debug!("{key:?}");

//             let decrypted_shared_secret: [u8; 16] =
// rsa.decrypt_pkcs1v15(&key.shared_secret)?;             let
// decrypted_verify_token: [u8; 4] = rsa.decrypt_pkcs1v15(&key.verify_token)?;

//             if decrypted_verify_token != verify_token {
//                 return Err(anyhow!("verify token mismatch"));
//             }

//             client_stream.enable_encryption(&decrypted_shared_secret,
// &decrypted_shared_secret);

//             let server_id_hash =
//                 crate::util::calc_server_id_hash(&decrypted_shared_secret,
// rsa.public_key_der());             let payload =
// crate::util::verify_session(&hello.name, server_id_hash)?;

//             state.init_player_data(hello.name, hello.uuid,
// payload.properties);

//             // Forward the original hello to the server last, after
// client-side             // encryption has been established.
//             server_stream.write_packet(packet)?;
//         }
//         // 0x01 key
//         0x01 => {
//             // Normally consumed in the 0x00 path to avoid races; ignore if
// it             // appears here (do not forward).
//             trace!("Serverbound (0x01 key) ignored: {packet:?}");
//         }
//         // 0x02 custom_query_answer
//         0x02 => {
//             trace!("Serverbound (0x02 custom_query_answer): {packet:?}");
//             server_stream.write_packet(packet)?;
//         }
//         // 0x03 login_acknowledged
//         0x03 => {
//             trace!("Serverbound (0x03 login_acknowledged): {packet:?}");
//             server_stream.write_packet(packet)?;
//             state.set_stage(ConnectionStage::Configuration);
//         }
//         // 0x04 cookie_response
//         0x04 => {
//             trace!("Serverbound (0x04 cookie_response): {packet:?}");
//             server_stream.write_packet(packet)?;
//         }
//         _ => return Err(anyhow!("Unknown packet id: {}", packet.id)),
//     }

//     Ok(())
// }
