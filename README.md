![bluetooth: tune BLE timeouts on Linux](assets/thumbnail.png)

# bluetooth

A small Linux CLI that changes the supervision timeout of a paired Bluetooth Low Energy (LE) device and stops or starts the BlueZ service.

The **supervision timeout** is how long a connection may go without a valid packet before it is considered lost. Raising it can help with devices that drop because of a weak or noisy signal.

## Requirements

- Linux with BlueZ and systemd (developed on Fedora KDE with BlueZ 5.88)
- A Rust toolchain with edition 2024 support (Rust 1.85 or newer)
- Root privileges

## Install

```bash
cargo build --release
sudo install -m755 target/release/bluetooth /usr/local/bin/bluetooth
```

## Usage

> **Warning:** `stop` disconnects every Bluetooth device. If your keyboard and mouse are both Bluetooth, have another input device at hand, or run `sudo sh -c 'bluetooth stop; sleep 10; bluetooth start'`.

```bash
sudo bluetooth stop
sudo bluetooth start
sudo bluetooth timeout AA:BB:CC:DD:EE:FF 5000
```

To find the address of a device:

```bash
bluetoothctl devices Paired
```

### `timeout <ADDRESS> <MILLIS>`

`MILLIS` must be a multiple of 10 between 100 and 32000. The command:

1. Stops the Bluetooth service.
2. Edits `Timeout` in the `[ConnectionParameters]` section of `/var/lib/bluetooth/<adapter>/<device>/info`.
3. Saves the original file as `info.bak`, if there is no backup yet.
4. Starts the service again, even if the edit failed.

The value must also satisfy the Bluetooth rule `timeout > (1 + latency) * max_interval * 2`, checked against the device's saved parameters.

| Option | Description |
|---|---|
| `--no-restart` | Only edit the file; do not stop or start the service |
| `--root <DIR>` | BlueZ storage directory (default `/var/lib/bluetooth`) |

### Restoring the original value

```bash
sudo sh -c 'systemctl stop bluetooth
for f in /var/lib/bluetooth/*/AA:BB:CC:DD:EE:FF/info.bak; do cp "$f" "${f%.bak}"; done
systemctl start bluetooth'
```

## Limitations

- Only LE devices with saved connection parameters are supported.
- A device can renegotiate its parameters after connecting and override your value.
- It does not fix radio interference, and it does not change a device's own sleep timer.

## Finding out why a device disconnects

```bash
sudo btmon -w /tmp/bt.snoop   # wait for a drop, then press Ctrl+C
sudo btmon -r /tmp/bt.snoop | grep -A6 "Disconnect Complete"
```

`Connection Timeout (0x08)` means the link was lost, where a longer timeout may help. `Remote User Terminated (0x13)` means the device closed the connection itself.

The capture records what you type. Do not enter passwords while it runs, and do not share the file.

Also worth trying: use 5 GHz Wi-Fi, and keep USB Bluetooth adapters away from USB 3 ports.

## Development

```bash
cargo test
cargo clippy --all-targets
```

Tests work on temporary directories and do not touch the Bluetooth service.

```
src/main.rs     command dispatch and file update
src/cli.rs      command-line definition
src/params.rs   address and timeout validation
src/info.rs     BlueZ info file editing
src/service.rs  systemctl calls
tests/cli.rs    integration tests
```

The release profile is tuned for size (`opt-level = "z"`, LTO, one codegen unit, `panic = "abort"`, stripped symbols), and `clap` is built without colors and suggestions.

## License

[MIT](LICENSE)
