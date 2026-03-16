//! Status request handler.
//!
//! Responds to server list pings with a hardcoded status and echoes the
//! ping packet back as a pong.

use flint_protocol::status::{
    Players,
    Response,
    StatusResponse,
    Version,
};
use flint_protocol::types::{
    Packet,
    TextComponent,
};
use tracing::debug;

use crate::connection::Connection;
use crate::error::Error;

/// Handles the status ping flow: responds with a hardcoded server list entry
/// and echoes the ping.
pub async fn handle_status(mut client: Connection) -> Result<(), Error> {
    debug!("Handling status request");

    // 1. Client sends status request
    _ = client.read_raw().await?;

    // 2. Proxy sends custom status response
    let response = StatusResponse {
        response: Response {
            version: Version {
                name: "1.21.8".into(),
                protocol: 772,
            },
            players: Some(Players {
                max: 100,
                online: 0,
                sample: None,
            }),
            description: Some({
                let mut component = TextComponent::literal("A Flint proxy 🦀");
                component.color = Some("#d34516".to_owned());
                component
            }),
            favicon: None,
        },
    };
    client.send(Packet::new(0x00, response)).await?;

    // 3. Ping request -> answer back as pong response
    let ping = client.read_raw().await?;
    client.send_raw(ping).await?;

    debug!("Status request complete");
    Ok(())
}
