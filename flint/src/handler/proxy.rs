//! Bidirectional packet forwarding between client and server.

use tokio::select;
use tracing::{
    debug,
    trace,
};

use crate::client::ClientSession;
use crate::connection::Connection;
use crate::error::Error;

/// Forwards packets between the client and server in both directions.
///
/// Returns when either side closes the connection.
pub async fn proxy_loop(
    mut client: ClientSession,
    mut server: Connection,
) -> Result<(), Error> {
    debug!("Starting proxy loop");

    loop {
        select! {
            res = client.read_raw() => {
                if let Err(Error::StreamClosed) = res {
                    return Ok(());
                }

                let frame = res?;
                trace!(id = frame.id(), len = frame.data().len(), "C -> S");

                server.send_raw(frame).await?;
            },
            res = server.read_raw() => {
                if let Err(Error::StreamClosed) = res {
                    return Ok(());
                }

                let frame = res?;
                trace!(id = frame.id(), len = frame.data().len(), "S -> C");

                client.send_raw(frame).await?;
            },
        }
    }
}
