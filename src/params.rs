use anyhow::{Result, ensure};

/// Validates a MAC address and returns in UPPERCASE, like BlueZ name its folders.
pub fn parse_address(text: &str) -> Result<String> {
    let parts: Vec<&str> = text.split(':').collect();
    let valid = parts.len() == 6
        && parts
            .iter()
            .all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_hexdigit()));
    ensure!(valid, "Invalid address: use the format AA:BB:CC:DD:EE:FF");
    Ok(text.to_ascii_uppercase())
}

/// Converts milliseconds to the protocol unit (10 ms).
pub fn timeout_units(millis: u32) -> Result<u16> {
    ensure!(
        (100..=32_000).contains(&millis),
        "Timeout must be between 100 and 32000 ms"
    );
    ensure!(millis % 10 == 0, "Timeout must be a multiple of 10 ms");
    Ok((millis / 10) as u16)
}

/// Bluetooth rule: timeout > (1 + latency) * max_interval * 2.
/// With timeout in 10 ms and interval in 1.25 ms units:
/// timeout * 4 > (1 + latency) * max_interval.
pub fn check(timeout: u16, max_interval: u16, latency: u16) -> Result<()> {
    ensure!(
        u32::from(timeout) * 4 > (1 + u32::from(latency)) * u32::from(max_interval),
        "Timeout is too short for the current interval and latency"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_milliseconds() {
        assert_eq!(timeout_units(5000).unwrap(), 500);
    }

    #[test]
    fn rejects_out_of_range() {
        for ms in [0, 90, 105, 32_010] {
            assert!(timeout_units(ms).is_err(), "{ms}");
        }
    }

    #[test]
    fn respects_latency() {
        // (1 + 44) * 12 = 540
        assert!(check(135, 12, 44).is_err());
        assert!(check(136, 12, 44).is_ok());
    }

    #[test]
    fn valida_endereco() {
        assert_eq!(
            parse_address("aa:bb:cc:dd:ee:0f").unwrap(),
            "AA:BB:CC:DD:EE:0F"
        );
        for bad in ["", "xyz", "AA:BB:CC:DD:EE", "../..:BB:CC:DD:EE:FF"] {
            assert!(parse_address(bad).is_err(), "{bad}")
        }
    }
}
