use anyhow::{Context, Result};
use bluetooth::{
    cli::{Cli, Command},
    info, params, service,
};
use clap::Parser;
use std::{fs, path::Path};

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Stop => service::stop(),
        Command::Start => service::start(),
        Command::Timeout {
            address,
            millis,
            no_restart,
            root,
        } => {
            if no_restart {
                return set_timeout(&root, &address, millis);
            }
            // Bluetooth needs to be stoped to not replace the entire file.
            service::stop()?;
            let result = set_timeout(&root, &address, millis);
            // Starts even if the edition fail, because we cant stay withou keyboard!!!
            service::start()?;
            result
        }
    }
}

/// Applies to <root>/<adapter>/<device>/info, storing a backup.
fn set_timeout(root: &Path, address: &str, millis: u32) -> Result<()> {
    let units = params::timeout_units(millis)?;
    let adapters =
        fs::read_dir(root).with_context(|| format!("Cannot read {} (use sudo)", root.display()))?;
    let path = adapters
        .filter_map(|entry| Some(entry.ok()?.path().join(address).join("info")))
        .find(|path| path.is_file())
        .context("Device not found")?;

    let content = fs::read_to_string(&path)?;
    let updated = info::set_timeout(&content, units)?;
    let backup = path.with_extension("bak");
    if !backup.exists() {
        fs::write(&backup, &content)?;
    }
    fs::write(&path, updated)?;
    println!(
        "Timeout of {address} = {millis} ms (backup at {})",
        backup.display()
    );
    Ok(())
}
