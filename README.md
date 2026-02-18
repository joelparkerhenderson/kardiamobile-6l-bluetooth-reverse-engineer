# KariaMobile 6L bluetooth reverse engineer

This repo is work in progress:

- Try a KardiaMobile 6L ECG/EKG device to record a person's heart signals
- Try Claude Code to reverse engineer the bluetooth data transfer protocol

## Claude Code Plan

We're building a Rust application to intercept and decode ECG data from the
AliveCor KardioMobile 6L via Bluetooth Low Energy (BLE). The KardioMobile 6L
transmits 6-lead ECG data (I, II, III, aVL, aVR, aVF) at 300 Hz / 14-bit
resolution over BLE. The BLE GATT protocol is proprietary and not publicly
documented — the first step is discovery.

Research identified:

- Known service UUID (from KardiaIO educational project): 713D0000-503E-4C75-BA94-3148F18D941E
- Data characteristic UUID: 713D0002-503E-4C75-BA94-3148F18D941E
- ATC file format: Block-based binary (ALIVE header, fmt/info/ecg blocks), 16-bit signed LE samples
- btleplug is the best Rust BLE crate for macOS (0.11.x, async/tokio, CoreBluetooth backend)
- FCC ID: 2ASFFAC019
- CVE-2022-41627: No encryption on AliveCor data transmission

### 1. Clone reference repositories

```sh
mkdir -p github.com/alivecor && cd $_
git clone https://github.com/alivecor/ATCpy.git
git clone https://github.com/alivecor/atc2json.git
```

Also clone the KardiaIO and kardiadecode projects for reference:

```sh
mkdir -p github.com/KardiaIO && cd $_
git clone https://github.com/KardiaIO/kardia-mobile-ios.git
mkdir -p github.com/joshuamcateer && cd $_
git clone https://github.com/joshuamcateer/kardiadecode.git
```

### 2. Scaffold Rust project

Create Cargo.toml and project structure:

```txt
src/
├── main.rs              # CLI entry point, tokio async runtime
├── ble/
│   ├── mod.rs           # BLE module exports
│   ├── scanner.rs       # BLE device discovery & enumeration
│   └── connection.rs    # Connect, discover services, subscribe to notifications
├── ecg/
│   ├── mod.rs
│   └── parser.rs        # Parse raw BLE notification bytes into ECG samples
└── atc/
    ├── mod.rs
    └── writer.rs         # Write captured data to ATC-compatible format
```

Dependencies:

```toml
[dependencies]
btleplug = "0.11"
tokio = { version = "1", features = ["full"] }
futures = "0.3"
uuid = "1"
log = "0.4"
env_logger = "0.11"
thiserror = "2"
clap = { version = "4", features = ["derive"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

### 3. Build BLE scanner (src/ble/scanner.rs)

Scan for all nearby BLE devices. Display:

- Device name / local name
- MAC address / peripheral ID
- RSSI signal strength
- Advertised service UUIDs

Filter for likely KardioMobile devices (name containing "Kardia", "AliveCor", "AC-", or advertising the known service UUID 713D0000-503E-4C75-BA94-3148F18D941E).

### 4. Build BLE connection & GATT explorer (src/ble/connection.rs)

Once a KardioMobile device is found:

1. Connect to the peripheral
2. Discover all GATT services
3. For each service, enumerate all characteristics (UUID, properties: read/write/notify/indicate)
4. Print full GATT service tree — this is the key reverse-engineering output
5. Subscribe to all notifiable characteristics and log raw bytes

### 5. Build ECG data parser (src/ecg/parser.rs)

Based on what we learn from step 4, parse the notification payloads:

- Expected: 16-bit signed LE integers at 300 Hz
- 6 leads may come as interleaved samples or separate characteristics
- Initially just dump raw hex + attempt int16 LE decoding

### 6. Build ATC/JSON writer (src/atc/writer.rs)

Write captured ECG data to:

- JSON format (compatible with atc2json output schema)
- Raw binary dump for offline analysis

## What was done

### 1. Cloned reference repos

- github.com/alivecor/ATCpy — Python ATC reader/writer
- github.com/alivecor/atc2json — Go ATC→JSON converter (gave us the exact binary format spec)
- github.com/KardiaIO/kardia-mobile-ios — Swift iOS BLE app (confirmed UUIDs and data handling)
- github.com/joshuamcateer/kardiadecode — ECG signal processing reference

### 2. Rust project (kardia-ble)

Three CLI commands:
┌───────────────────────────────────────┬────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│ Command │ Description │
├───────────────────────────────────────┼────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┤
│ cargo run -- scan │ Discovers all nearby BLE devices, highlights KardioMobile devices │
├───────────────────────────────────────┼────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┤
│ cargo run -- connect │ Connects to KardioMobile, prints full GATT service/characteristic tree, subscribes to notifications and logs raw bytes │
├───────────────────────────────────────┼────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┤
│ cargo run -- record -o ecg.json -d 30 │ Records ECG data for 30 seconds, writes JSON with raw hex + int16 samples │
└───────────────────────────────────────┴────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┘

Key modules:

- src/ble/scanner.rs — BLE device discovery, filters by known UUID 713D0000-503E-4C75-BA94-3148F18D941E and name prefixes
- src/ble/connection.rs — GATT service tree explorer + notification subscriber with hex/UTF-8/int16 decoding
- src/ecg/parser.rs — Accumulates BLE notification data, writes JSON recordings
- src/atc/writer.rs — ATC binary file writer (matches Alive File Format Spec: "ALIVE" header, block-based with checksums)

### 3. Key findings from research

- BLE Service UUID: 713D0000-503E-4C75-BA94-3148F18D941E
- EKG Characteristic UUID: 713D0002-503E-4C75-BA94-3148F18D941E
- ECG specs: 300 Hz, 14-bit, 6 leads (I, II, III, aVR, aVL, aVF), int16 LE samples
- CVE-2022-41627: No encryption on the data protocol
- FCC ID: 2ASFFAC019

## Next steps

1. Run cargo run -- scan with the KardioMobile 6L powered on nearby
2. Run cargo run -- connect to discover the actual GATT service tree
3. Analyze the raw notification data to confirm the packet format
4. Iterate on the parser based on real data
