use clap::Parser;

#[derive(Parser, Debug)]
#[command(about, version, author)]
pub struct Cli {
    #[arg(long, env, default_value = "35565")]
    pub proxy_port: u16,
    #[arg(long, env)]
    pub server_host: String,
    #[arg(long, env, default_value = "25565")]
    pub server_port: u16,
}
