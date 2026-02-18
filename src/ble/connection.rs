use btleplug::api::{CharPropFlags, Characteristic, Peripheral as _};
use futures::StreamExt;
use std::time::{Duration, Instant};

use super::scanner::find_kardia_peripheral;
use crate::ecg::parser::EcgAccumulator;

/// Connect to a KardioMobile device and print its full GATT service tree
pub async fn connect_and_explore(device_filter: Option<String>) -> anyhow::Result<()> {
    let (_manager, peripheral) =
        find_kardia_peripheral(device_filter.as_deref()).await?;

    println!("Connecting...");
    peripheral.connect().await?;
    println!("Connected. Discovering services...\n");

    peripheral.discover_services().await?;
    let services = peripheral.services();

    if services.is_empty() {
        println!("No GATT services found.");
        peripheral.disconnect().await?;
        return Ok(());
    }

    println!("=== GATT Service Tree ===\n");

    for service in &services {
        println!(
            "Service: {}",
            service.uuid.to_string().to_uppercase()
        );

        for characteristic in &service.characteristics {
            let props = format_properties(characteristic);
            println!(
                "  Characteristic: {}  [{}]",
                characteristic.uuid.to_string().to_uppercase(),
                props
            );

            // Try to read readable characteristics
            if characteristic.properties.contains(CharPropFlags::READ) {
                match peripheral.read(characteristic).await {
                    Ok(data) => {
                        println!("    Value (hex): {}", hex_string(&data));
                        if let Ok(s) = std::str::from_utf8(&data) {
                            if s.chars().all(|c| !c.is_control() || c == '\n') {
                                println!("    Value (utf8): {:?}", s);
                            }
                        }
                    }
                    Err(e) => {
                        println!("    Read error: {}", e);
                    }
                }
            }

            // List descriptors
            for descriptor in &characteristic.descriptors {
                println!(
                    "    Descriptor: {}",
                    descriptor.uuid.to_string().to_uppercase()
                );
            }
        }
        println!();
    }

    // Subscribe to all notifiable characteristics and log raw data
    let notifiable: Vec<&Characteristic> = services
        .iter()
        .flat_map(|s| &s.characteristics)
        .filter(|c| {
            c.properties.contains(CharPropFlags::NOTIFY)
                || c.properties.contains(CharPropFlags::INDICATE)
        })
        .collect();

    if !notifiable.is_empty() {
        println!("=== Subscribing to {} notifiable characteristic(s) ===", notifiable.len());
        println!("Press Ctrl+C to stop.\n");

        for characteristic in &notifiable {
            peripheral.subscribe(characteristic).await?;
            println!(
                "Subscribed to {}",
                characteristic.uuid.to_string().to_uppercase()
            );
        }

        let mut stream = peripheral.notifications().await?;
        let mut count = 0u64;

        while let Some(notification) = stream.next().await {
            count += 1;
            let uuid = notification.uuid.to_string().to_uppercase();
            let data = &notification.value;
            print!(
                "[{:>6}] {} ({} bytes): ",
                count, uuid, data.len()
            );
            println!("{}", hex_string(data));

            // Also try UTF-8 interpretation
            if let Ok(s) = std::str::from_utf8(data) {
                if s.chars().all(|c| !c.is_control() || c == '\n') {
                    println!("         UTF-8: {:?}", s);
                }
            }

            // Try int16 LE interpretation
            if data.len() >= 2 && data.len() % 2 == 0 {
                let samples: Vec<i16> = data
                    .chunks_exact(2)
                    .map(|chunk| i16::from_le_bytes([chunk[0], chunk[1]]))
                    .collect();
                println!("         int16 LE: {:?}", samples);
            }
        }
    }

    peripheral.disconnect().await?;
    println!("Disconnected.");
    Ok(())
}

/// Record ECG data from a KardioMobile device
pub async fn record_ecg(output_path: &str, duration: Option<Duration>) -> anyhow::Result<()> {
    let (_manager, peripheral) = find_kardia_peripheral(None).await?;

    println!("Connecting...");
    peripheral.connect().await?;
    println!("Connected. Discovering services...");
    peripheral.discover_services().await?;

    // Find the EKG characteristic
    let ekg_char = peripheral
        .services()
        .iter()
        .flat_map(|s| s.characteristics.clone())
        .find(|c| c.uuid == super::KARDIA_EKG_CHAR_UUID);

    let ekg_char = match ekg_char {
        Some(c) => c,
        None => {
            // Fall back: subscribe to all notifiable characteristics
            println!("EKG characteristic not found by UUID. Subscribing to all notifiable characteristics...");
            let chars: Vec<Characteristic> = peripheral
                .services()
                .iter()
                .flat_map(|s| s.characteristics.clone())
                .filter(|c| c.properties.contains(CharPropFlags::NOTIFY))
                .collect();

            if chars.is_empty() {
                anyhow::bail!("No notifiable characteristics found on device.");
            }
            chars[0].clone()
        }
    };

    println!(
        "Subscribing to characteristic {}...",
        ekg_char.uuid.to_string().to_uppercase()
    );
    peripheral.subscribe(&ekg_char).await?;

    let mut stream = peripheral.notifications().await?;
    let mut accumulator = EcgAccumulator::new();
    let start = Instant::now();

    let dur_str = match duration {
        Some(d) => format!("{} seconds", d.as_secs()),
        None => "until Ctrl+C".to_string(),
    };
    println!("Recording ECG data for {}...\n", dur_str);

    while let Some(notification) = stream.next().await {
        accumulator.push_raw(&notification.value);

        let elapsed = start.elapsed();
        let sample_count = accumulator.sample_count();
        print!("\r  Elapsed: {:.1}s | Samples: {} | Bytes: {}",
            elapsed.as_secs_f64(),
            sample_count,
            accumulator.byte_count(),
        );

        if let Some(max_dur) = duration {
            if elapsed >= max_dur {
                println!();
                break;
            }
        }
    }

    println!("\nRecording complete. Writing to {}...", output_path);
    accumulator.write_json(output_path)?;

    peripheral.unsubscribe(&ekg_char).await?;
    peripheral.disconnect().await?;
    println!("Done. Disconnected.");
    Ok(())
}

fn format_properties(characteristic: &Characteristic) -> String {
    let mut props = Vec::new();
    let p = characteristic.properties;
    if p.contains(CharPropFlags::READ) {
        props.push("READ");
    }
    if p.contains(CharPropFlags::WRITE) {
        props.push("WRITE");
    }
    if p.contains(CharPropFlags::WRITE_WITHOUT_RESPONSE) {
        props.push("WRITE_NO_RESP");
    }
    if p.contains(CharPropFlags::NOTIFY) {
        props.push("NOTIFY");
    }
    if p.contains(CharPropFlags::INDICATE) {
        props.push("INDICATE");
    }
    if p.contains(CharPropFlags::BROADCAST) {
        props.push("BROADCAST");
    }
    props.join(", ")
}

fn hex_string(data: &[u8]) -> String {
    data.iter().map(|b| format!("{:02X}", b)).collect::<Vec<_>>().join(" ")
}
