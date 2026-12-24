//! Edits the BlueZ `info` file, keeping the rest of its content.
use anyhow::{Context, Result};

use crate::params;

const SECTION: &str = "[ConnectionParameters]";

pub fn set_timeout(content: &str, timeout: u16) -> Result<String> {
    let mut lines: Vec<String> = content.lines().map(String::from).collect();
    let start = lines
        .iter()
        .position(|l| l.trim() == SECTION)
        .context("The file has no [ConnectionParameters] section")?;
    let end = lines[start + 1..]
        .iter()
        .position(|l| l.starts_with('['))
        .map_or(lines.len(), |i| start + 1 + i);
    let section = &mut lines[start + 1..end];

    let read = |key: &str| -> Result<u16> {
        section
            .iter()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
            .with_context(|| format!("Missing key {key}"))?
            .trim()
            .parse()
            .with_context(|| format!("Invalid value in {key}"))
    };
    params::check(timeout, read("MaxInterval")?, read("Latency")?)?;

    let line = section
        .iter_mut()
        .find(|l| l.starts_with("Timeout="))
        .context("Missing key Timeout")?;
    *line = format!("Timeout={timeout}");

    Ok(lines.join("\n") + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    const INFO: &str = "[General]\nName=Keyboard\n\n[ConnectionParameters]\nMinInterval=6\nMaxInterval=12\nLatency=44\nTimeout=216\n\n[DeviceID]\nVendor=1133\n";

    #[test]
    fn changes_only_the_timeout() {
        let out = set_timeout(INFO, 500).unwrap();
        assert_eq!(out, INFO.replace("Timeout=216", "Timeout=500"));
    }

    #[test]
    fn fails_without_the_section() {
        assert!(set_timeout("[General]\nName=x\n", 500).is_err());
    }
}
