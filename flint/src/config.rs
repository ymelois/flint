//! Configuration for the proxy.

use std::collections::HashMap;
use std::io::Error as IoError;
use std::net::SocketAddr;
use std::path::Path;

use serde::de::Error as SerdeDeserializeError;
use serde::{
    Deserialize,
    Deserializer,
};
use tokio::fs;
use toml::de::Error as TomlDeserializeError;
use tracing::debug;

/// Error which can occur on the proxy configuration.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Configuration file reading error.
    #[error("Configuration file reading error: {0}")]
    ReadFile(IoError),

    /// Configuration file parsing error.
    #[error("Configuration file parsing error: {0}")]
    ParseFile(TomlDeserializeError),
}

/// Configuration file.
#[derive(Debug)]
pub struct Config {
    /// Proxy configuration.
    pub proxy: Proxy,
    /// Servers configurations.
    pub servers: HashMap<String, Server>,
}

/// Proxy configuration.
#[derive(Debug, Deserialize)]
pub struct Proxy {
    /// The address the proxy will bind to.
    pub bind: SocketAddr,
    /// The default server the proxy will try to connect to on client
    /// connection.
    pub default_server: String,
}

/// Server configuration.
#[derive(Debug, Deserialize)]
pub struct Server {
    /// The address the proxied server is bounded to.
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
                "at lease one server should be configured",
            ));
        }

        if !raw.servers.contains_key(&raw.proxy.default_server) {
            return Err(SerdeDeserializeError::custom(format!(
                "default_server '{}' does not match any server name",
                raw.proxy.default_server
            )));
        }

        Ok(Config {
            proxy: raw.proxy,
            servers: raw.servers,
        })
    }
}

/// Custom deserialize function to map server items to a `HashMap` with the
/// server name as key.
fn deserialize_servers<'de, D>(deserializer: D) -> Result<HashMap<String, Server>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    struct ServerWithName {
        name: String,
        address: SocketAddr,
    }

    let servers = Vec::<ServerWithName>::deserialize(deserializer)?;
    let servers = servers
        .into_iter()
        .map(|s| {
            (s.name, Server {
                address: s.address,
            })
        })
        .collect();

    Ok(servers)
}

impl Config {
    /// Read the configuration file.
    pub async fn read<P>(path: P) -> Result<Self, Error>
    where
        P: AsRef<Path>,
    {
        let bytes = fs::read(path).await.map_err(Error::ReadFile)?;
        let config = toml::from_slice(&bytes).map_err(Error::ParseFile)?;
        debug!(?config);
        Ok(config)
    }

    /// Get the default server.
    pub fn default_server(&self) -> &Server {
        let default_server = &self.proxy.default_server;

        assert!(
            self.servers.contains_key(default_server),
            "Config implements custom Deserialize which verifies the default server exists"
        );

        &self.servers[default_server]
    }
}
