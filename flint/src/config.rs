//! Configuration for the proxy.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::Path;

use serde::de::Error as SerdeDeserializeError;
use serde::{
    Deserialize,
    Deserializer,
};
use tokio::fs;
use tracing::debug;

use crate::error::Error;

/// Configuration file.
#[derive(Debug)]
pub struct Config {
    /// Proxy configuration.
    pub proxy: Proxy,
    /// Backend server configurations keyed by name.
    pub servers: HashMap<String, Server>,
}

/// The default compression threshold in bytes, matching vanilla servers.
const DEFAULT_COMPRESSION_THRESHOLD: u32 = 256;

/// Proxy configuration.
#[allow(
    clippy::struct_excessive_bools,
    reason = "these are independent configuration flags, not state"
)]
#[derive(Debug, Deserialize)]
pub struct Proxy {
    /// The address the proxy will bind to.
    pub bind: SocketAddr,
    /// The default server the proxy will try to connect to on client
    /// connection.
    pub default_server: String,
    /// Whether to accept client transfers from other servers.
    #[serde(default)]
    pub accepts_transfers: bool,
    /// Whether the proxy authenticates players with Mojang's session servers.
    /// Implies `encryption_enabled`.
    #[serde(default)]
    pub online_mode: bool,
    /// Whether packet encryption is enabled between the client and the proxy.
    /// Always enabled when `online_mode` is true.
    #[serde(default)]
    pub encryption_enabled: bool,
    /// Whether packet compression is enabled.
    #[serde(default = "enabled_by_default")]
    pub compression_enabled: bool,
    /// The compression threshold in bytes. Packets larger than this value
    /// will be compressed.
    #[serde(default = "default_compression_threshold")]
    pub compression_threshold: u32,
}

/// Returns `true`.
fn enabled_by_default() -> bool { true }

/// Returns the default compression threshold.
fn default_compression_threshold() -> u32 { DEFAULT_COMPRESSION_THRESHOLD }

/// Server configuration.
#[derive(Debug, Deserialize)]
pub struct Server {
    /// The address the proxied server is bound to.
    pub address: SocketAddr,
}

impl<'de> Deserialize<'de> for Config {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct Raw {
            proxy: Proxy,
            #[serde(deserialize_with = "deserialize_servers")]
            servers: HashMap<String, Server>,
        }

        let raw = Raw::deserialize(deserializer)?;

        if raw.servers.is_empty() {
            return Err(SerdeDeserializeError::custom(
                "at least one server should be configured",
            ));
        }

        if !raw.servers.contains_key(&raw.proxy.default_server) {
            return Err(SerdeDeserializeError::custom(format!(
                "default_server '{}' does not match any server name",
                raw.proxy.default_server
            )));
        }

        for (name, server) in &raw.servers {
            if server.address == raw.proxy.bind {
                return Err(SerdeDeserializeError::custom(format!(
                    "server '{name}' address collides with the proxy bind address",
                )));
            }
        }

        Ok(Config {
            proxy: raw.proxy,
            servers: raw.servers,
        })
    }
}

/// Deserializes a list of named servers into a `HashMap` keyed by name.
fn deserialize_servers<'de, D>(deserializer: D) -> Result<HashMap<String, Server>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    struct ServerWithName {
        name: String,
        address: SocketAddr,
    }

    let list = Vec::<ServerWithName>::deserialize(deserializer)?;
    let mut servers = HashMap::with_capacity(list.len());

    for s in list {
        if servers.contains_key(&s.name) {
            return Err(SerdeDeserializeError::custom(format!(
                "duplicate server name '{}'",
                s.name,
            )));
        }
        servers.insert(s.name, Server {
            address: s.address,
        });
    }

    Ok(servers)
}

impl Config {
    /// Reads and parses the configuration file at `path`.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be read or parsed.
    pub async fn read<P>(path: P) -> Result<Self, Error>
    where
        P: AsRef<Path>,
    {
        let bytes = fs::read(path).await?;
        let config = toml::from_slice(&bytes)?;
        debug!(?config);
        Ok(config)
    }

    /// Returns the default server entry.
    pub fn default_server(&self) -> &Server {
        let default_server = &self.proxy.default_server;

        assert!(
            self.servers.contains_key(default_server),
            "Config implements custom Deserialize which verifies the default server exists"
        );

        &self.servers[default_server]
    }
}
