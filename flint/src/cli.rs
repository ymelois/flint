//! Command line interface (CLI) module.

use std::path::PathBuf;

use clap::Parser;

/// CLI arguments.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// The config file path.
    #[arg(short, long = "config", default_value = "flint.toml")]
    pub config_path: PathBuf,
}
