//! Status state packets.
//!
//! Used for server list ping: the client requests server information
//! and latency without logging in.

mod status_response;

pub use status_response::{
    Player,
    Players,
    Response,
    StatusResponse,
    Version,
};
