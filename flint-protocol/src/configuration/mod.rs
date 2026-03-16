//! Configuration state packets.
//!
//! Exchanged after the login phase completes. Used for server resource packs,
//! feature flags, registry data, and other setup before entering play.

mod disconnect;

pub use disconnect::ConfigurationDisconnect;
