use std::{fs, process::Command};

const DEV: &str = "11:22:33:44:55:66";

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_bluetooth"))
}

#[test]
fn invalid_address() {
    let out = bin().args(["timeout", "xyz", "5000"]).output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("Invalid address"));
}

#[test]
fn changes_file_and_creates_backup() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("AA:BB:CC:DD:EE:FF").join(DEV);
    fs::create_dir_all(&dir).unwrap();
    let original = "[ConnectionParameters]\nMaxInterval=12\nLatency=44\nTimeout=216\n";
    fs::write(dir.join("info"), original).unwrap();

    let status = bin()
        .args(["timeout", DEV, "5000", "--no-restart", "--root"])
        .arg(root.path())
        .status()
        .unwrap();

    assert!(status.success());
    let info = fs::read_to_string(dir.join("info")).unwrap();
    assert!(info.contains("Timeout=500"));
    assert_eq!(fs::read_to_string(dir.join("info.bak")).unwrap(), original);
}
