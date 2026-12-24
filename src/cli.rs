use std::path::PathBuf;

use crate::params;
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "bluetooth", version, about = "Bluetooth Control")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Stops the bluetooth service
    Stop,
    /// Starts the bluetooth service
    Start,
    /// Changes a device LE timeout (root require)
    Timeout {
        #[arg(value_parser = params::parse_address)]
        address: String,
        /// Timeout in miliseconds (100 to 32000)
        millis: u32,
        /// Edits only the file, whitout start/stop the service
        #[arg(long)]
        no_restart: bool,
        #[arg(long, default_value = "/var/lib/bluetooth")]
        root: PathBuf,
    },
}
