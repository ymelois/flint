//! Login handlers for both the client-facing and server-facing sides.

use flint_protocol::configuration::ConfigurationDisconnect;
use flint_protocol::handshake::{
    Handshake,
    Intent,
};
use flint_protocol::login::{
    LoginCompression,
    LoginDisconnect,
    LoginFinished,
    ServerboundHello,
};
use flint_protocol::types::{
    Bounded,
    GameProfile,
    Packet,
    TextComponent,
    VarInt,
};
use tracing::{
    debug,
    warn,
};

use crate::client::ClientSession;
use crate::connection::Connection;
use crate::error::Error;
use crate::server::ServerRegistry;

/// Performs the proxy-side login sequence: reads the hello, enables
/// compression, and sends login finished.
pub async fn handle_client_login(
    mut client: Connection,
    registry: &ServerRegistry,
    transferred: bool,
) -> Result<ClientSession, Error> {
    let config = registry.config();

    // 1. Client sends serverbound hello
    let hello = client.read::<ServerboundHello>().await?.into_inner();
    debug!(name = %hello.name, uuid = %hello.profile_id, "Client login hello");

    // 2. Packet encryption (always required when online_mode is enabled)
    if config.proxy.encryption_enabled || config.proxy.online_mode {
        todo!("implement packet encryption between client and proxy");
    }

    // 3. Mojang session verification
    if config.proxy.online_mode {
        todo!("implement Mojang session verification");
    }

    // 4. Send login compression if enabled
    if config.proxy.compression_enabled {
        let threshold = VarInt::from(config.proxy.compression_threshold);
        let login_compression = LoginCompression {
            compression_threshold: threshold,
        };
        client.send(Packet::new(0x03, login_compression)).await?;

        // Enable compression on the client connection after sending the packet.
        // All subsequent packets (both directions) use the compressed format.
        client.set_compression_threshold(threshold);
        debug!(threshold = threshold.value(), "Enabled client compression");
    }

    // 5. Proxy sends login finished
    let game_profile = GameProfile {
        id: hello.profile_id,
        name: hello.name,
        properties: vec![],
    };
    let login_finished = LoginFinished {
        game_profile: game_profile.clone(),
    };
    client.send(Packet::new(0x02, login_finished)).await?;

    // 6. Client sends login acknowledge
    _ = client.read_raw().await?;
    debug!("Client login complete");

    let session = ClientSession::new(client, game_profile, transferred);
    Ok(session)
}

/// Performs the login sequence with the backend server on behalf of the client.
pub async fn handle_server_login(
    server: &mut Connection,
    client: &mut ClientSession,
    handshake: Packet<Handshake>,
) -> Result<(), Error> {
    let server_addr = server.addr;
    let server_ip = server_addr.ip();
    let server_port = server_addr.port();

    // 1. Send handshake with login intent
    let handshake = Handshake {
        protocol_version: handshake.protocol_version,
        hostname: Bounded(server_ip.to_string()),
        port: server_port,
        intention: Intent::Login,
    };
    server.send(Packet::new(0x00, handshake)).await?;

    // 2. Send serverbound hello with the authenticated player info
    let hello = ServerboundHello {
        name: client.game_profile.name.clone(),
        profile_id: client.game_profile.id,
    };
    server.send(Packet::new(0x00, hello)).await?;

    // TODO: handle profile forwarding (Bungeecord/Velocity)

    // 3. Read server responses until login finished
    loop {
        let raw_packet = server.read_raw().await?;
        match raw_packet.id() {
            0x01 => {
                // Clientbound hello (encryption request) means the backend
                // has online-mode enabled, which the proxy does not support.
                warn!(server = %server_addr, "Backend server has online-mode enabled");
                let reason =
                    TextComponent::literal("The backend server must have online-mode disabled.");
                let disconnect = ConfigurationDisconnect {
                    reason,
                };
                client.send(Packet::new(0x02, disconnect)).await?;
                return Err(Error::BackendOnlineMode);
            }
            0x03 => {
                // login compression
                let compression = Packet::<LoginCompression>::from_raw(raw_packet)?;
                let threshold = compression.compression_threshold;
                server.set_compression_threshold(threshold);
                debug!(threshold = threshold.value(), "Enabled server compression");
            }
            0x02 => {
                // login finished
                debug!("Server login complete");
                break;
            }
            id => {
                warn!(packet_id = id, "Unexpected packet during server login");
                todo!("handle or forward missing packet: {raw_packet:?}")
            }
        }
    }

    // 4. Send login acknowledge
    server.send(Packet::new(0x03, ())).await?;

    Ok(())
}

/// Disconnects a client during the login phase with a reason.
///
/// Reads the client's hello first, then sends the disconnect packet.
pub async fn disconnect_login(
    mut client: Connection,
    reason: TextComponent,
) -> Result<(), Error> {
    // Read the client's hello before disconnecting.
    _ = client.read::<ServerboundHello>().await?;

    let disconnect = LoginDisconnect {
        reason,
    };
    client.send(Packet::new(0x00, disconnect)).await?;

    Ok(())
}
