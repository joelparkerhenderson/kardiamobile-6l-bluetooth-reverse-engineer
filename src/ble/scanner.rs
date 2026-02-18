use btleplug::api::{Central, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::{Manager, Peripheral};
use std::collections::HashMap;
use std::time::Duration;

use super::{is_kardia_name, KARDIA_SERVICE_UUID};

pub async fn scan(duration: Duration) -> anyhow::Result<()> {
    let manager = Manager::new().await?;
    let adapters = manager.adapters().await?;

    if adapters.is_empty() {
        anyhow::bail!("No Bluetooth adapters found. Check System Settings > Privacy > Bluetooth.");
    }

    let adapter = &adapters[0];
    println!("Using adapter: {:?}", adapter.adapter_info().await?);
    println!("Scanning for {} seconds...\n", duration.as_secs());

    adapter.start_scan(ScanFilter::default()).await?;
    tokio::time::sleep(duration).await;
    adapter.stop_scan().await?;

    let peripherals = adapter.peripherals().await?;

    if peripherals.is_empty() {
        println!("No BLE devices found.");
        return Ok(());
    }

    // Deduplicate and collect device info
    let mut devices: HashMap<String, DeviceInfo> = HashMap::new();

    for peripheral in &peripherals {
        let props = match peripheral.properties().await? {
            Some(p) => p,
            None => continue,
        };

        let id = peripheral.id().to_string();
        let name = props.local_name.unwrap_or_default();
        let rssi = props.rssi.unwrap_or(0);
        let service_uuids: Vec<String> = props
            .services
            .iter()
            .map(|u| u.to_string().to_uppercase())
            .collect();

        let is_kardia = is_kardia_name(&name)
            || props.services.contains(&KARDIA_SERVICE_UUID);

        devices.insert(
            id.clone(),
            DeviceInfo {
                id,
                name,
                rssi,
                service_uuids,
                is_kardia,
            },
        );
    }

    // Sort: KardioMobile devices first, then by RSSI (strongest first)
    let mut sorted: Vec<&DeviceInfo> = devices.values().collect();
    sorted.sort_by(|a, b| b.is_kardia.cmp(&a.is_kardia).then(b.rssi.cmp(&a.rssi)));

    println!(
        "{:<40} {:<30} {:>6} {:>8}  {}",
        "ID", "NAME", "RSSI", "KARDIA?", "SERVICES"
    );
    println!("{}", "-".repeat(110));

    for dev in &sorted {
        let kardia_flag = if dev.is_kardia { " <<<" } else { "" };
        let services = if dev.service_uuids.is_empty() {
            String::from("(none)")
        } else {
            dev.service_uuids.join(", ")
        };
        let name = if dev.name.is_empty() {
            "(unknown)"
        } else {
            &dev.name
        };

        println!(
            "{:<40} {:<30} {:>4} dBm {:>7}  {}",
            dev.id, name, dev.rssi, kardia_flag, services
        );
    }

    let kardia_count = sorted.iter().filter(|d| d.is_kardia).count();
    println!(
        "\nFound {} device(s) total, {} likely KardioMobile.",
        sorted.len(),
        kardia_count
    );

    if kardia_count > 0 {
        println!("\nUse `kardia-ble connect` to explore the GATT service tree.");
    }

    Ok(())
}

/// Find the first KardioMobile peripheral, or a peripheral matching the given name/id
pub async fn find_kardia_peripheral(
    device_filter: Option<&str>,
) -> anyhow::Result<(Manager, Peripheral)> {
    let manager = Manager::new().await?;
    let adapters = manager.adapters().await?;

    if adapters.is_empty() {
        anyhow::bail!("No Bluetooth adapters found.");
    }

    let adapter = &adapters[0];
    println!("Scanning for KardioMobile device...");
    adapter.start_scan(ScanFilter::default()).await?;
    tokio::time::sleep(Duration::from_secs(5)).await;

    let peripherals = adapter.peripherals().await?;

    for peripheral in peripherals {
        let props = match peripheral.properties().await? {
            Some(p) => p,
            None => continue,
        };

        let name = props.local_name.clone().unwrap_or_default();
        let id = peripheral.id().to_string();

        let matches = if let Some(filter) = device_filter {
            name.contains(filter) || id.contains(filter)
        } else {
            is_kardia_name(&name) || props.services.contains(&KARDIA_SERVICE_UUID)
        };

        if matches {
            adapter.stop_scan().await?;
            println!("Found device: {} ({})", name, id);
            return Ok((manager, peripheral));
        }
    }

    anyhow::bail!(
        "No KardioMobile device found. Make sure the device is powered on and nearby."
    )
}

struct DeviceInfo {
    id: String,
    name: String,
    rssi: i16,
    service_uuids: Vec<String>,
    is_kardia: bool,
}
