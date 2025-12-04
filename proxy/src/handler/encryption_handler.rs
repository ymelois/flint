use std::sync::Arc;

use packet_io::{
    Packet,
    PacketId as _,
};
use protocol::login::{
    ClientboundHello,
    Key,
    LoginDisconnect,
    LoginFinished,
    ServerboundHello,
};
use protocol::play::{
    ChatSessionUpdate,
    PlayerInfoUpdate,
};
use protocol::types::TextComponent;
use tracing::debug;

use super::Status;
use crate::Direction;
use crate::context::{
    ConnectionContext,
    ConnectionStage,
    Player,
    PlayerContext,
    PlayerUuid,
    ProxyContext,
};
use crate::error::Error;
use crate::state::ProxyState;
use crate::util::packet_ext::{
    FromPacket as _,
    PacketDuplexExt as _,
    ToPacket as _,
};
use crate::util::{
    calc_offline_uuid,
    calc_server_id_hash,
    verify_session,
};

pub async fn encryption_handler(
    proxy_state: &ProxyState,
    proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    match conn_context.stage {
        ConnectionStage::Handshake => Ok(Status::Pass),
        ConnectionStage::Status => Ok(Status::Pass),
        ConnectionStage::Login => {
            handle_login(
                proxy_state,
                proxy_context,
                conn_context,
                player_context,
                direction,
                packet,
            )
            .await
        }
        ConnectionStage::Configuration => Ok(Status::Pass),
        ConnectionStage::Play => {
            handle_play(
                proxy_state,
                proxy_context,
                conn_context,
                player_context,
                direction,
                packet,
            )
            .await
        }
    }
}

async fn handle_login(
    proxy_state: &ProxyState,
    proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    match (direction, packet.id()) {
        (Direction::Clientbound, ClientboundHello::ID) => {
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
                .write_packet(login_disconnect.to_packet()?)
                .await?;

            Ok(Status::Break)
        }
        (Direction::Clientbound, LoginFinished::ID) => {
            let mut login_finished = LoginFinished::from_packet(packet)?;
            debug!("Received: {login_finished:?}");

            let player = player_context.player()?;

            login_finished.uuid = *player.uuid.single();
            login_finished
                .properties
                .extend_from_slice(&player.properties);
            debug!("Sending: {login_finished:?}");

            conn_context
                .client
                .write_packet(login_finished.to_packet()?)
                .await?;

            Ok(Status::Continue)
        }
        (Direction::Serverbound, ServerboundHello::ID) => {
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
                .write_packet(clientbound_hello.to_packet()?)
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

            let player = Player {
                name: payload.name,
                uuid: PlayerUuid::Online {
                    online_uuid: payload.id,
                    offline_uuid,
                },
                properties: payload.properties,
            };
            let player = Arc::new(player);

            proxy_state.add_player(Arc::clone(&player))?;

            player_context.player = Some(Arc::clone(&player));

            serverbound_hello.uuid = offline_uuid;
            debug!("Sending: {serverbound_hello:?}");

            conn_context
                .server
                .write_packet(serverbound_hello.to_packet()?)
                .await?;

            Ok(Status::Continue)
        }
        (Direction::Serverbound, Key::ID) => {
            // Consumed in the serverbound_hello path to enable packet encryption between
            // the proxy and the client without the server noticing.
            //
            // We should never get here by normal means.
            Err(Error::InvalidPacket {
                id: packet.id(),
            })
        }
        _ => Ok(Status::Pass),
    }
}

async fn handle_play(
    proxy_state: &ProxyState,
    _proxy_context: &ProxyContext,
    conn_context: &mut ConnectionContext,
    _player_context: &mut PlayerContext,
    direction: Direction,
    packet: &Packet<'static>,
) -> Result<Status, Error> {
    match (direction, packet.id()) {
        (Direction::Clientbound, PlayerInfoUpdate::ID) => {
            let mut player_info_update = PlayerInfoUpdate::from_packet(packet)?;
            debug!("Received {player_info_update:?}");

            let players = proxy_state.get_players().await?;

            // Restore players properties
            for player_info in &mut player_info_update.players {
                let player_offline_uuid = PlayerUuid::Offline {
                    offline_uuid: player_info.uuid,
                };

                if let Some(player) = players.get(&player_offline_uuid) {
                    player_info.uuid = *player.uuid.single();

                    if let Some(add_player) = &mut player_info.actions.add_player {
                        add_player.property.extend_from_slice(&player.properties);
                    }
                }
            }
            debug!("Sending: {player_info_update:?}");

            conn_context
                .client
                .write_packet(player_info_update.to_packet()?)
                .await?;

            Ok(Status::Continue)
        }
        (Direction::Serverbound, ChatSessionUpdate::ID) => {
            let chat_session_update = ChatSessionUpdate::from_packet(packet)?;
            debug!("Received {chat_session_update:?}");

            // TODO: Implement chat session update

            // Skip sending packet to work around
            // "Invalid signature for profile public key"
            // error the client would received

            Ok(Status::Continue)
        }
        _ => Ok(Status::Pass),
    }
}
