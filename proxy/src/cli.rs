//! Command line interface (CLI) module.

use std::net::IpAddr;

use clap::Parser;

/// CLI arguments.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// The proxy IP.
    #[arg(long, env, default_value = "127.0.0.1")]
    pub proxy_ip: IpAddr,
    /// The proxy port.
    #[arg(long, env, default_value = "35565")]
    pub proxy_port: u16,
    /// The proxied server IP.
    #[arg(long, env, default_value = "127.0.0.1")]
    pub server_ip: IpAddr,
    /// The proxied server port.
    #[arg(long, env, default_value = "25565")]
    pub server_port: u16,
}
