use anyhow::{Context, Result, ensure};
use std::process::Command;

fn systemctl(action: &str) -> Result<()> {
    let status = Command::new("systemctl")
        .args([action, "bluetooth.service"])
        .status()
        .context("Cant execute systemctl")?;
    ensure!(status.success(), "systemctl {action} failed");
    Ok(())
}

pub fn stop() -> Result<()> {
    systemctl("stop")
}

pub fn start() -> Result<()> {
    systemctl("start")
}
