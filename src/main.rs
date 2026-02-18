mod atc;
mod ble;
mod ecg;

use clap::{Parser, Subcommand};
use std::time::Duration;

#[derive(Parser)]
#[command(name = "kardia-ble")]
#[command(about = "KardioMobile 6L Bluetooth Low Energy ECG interceptor")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Scan for nearby BLE devices
    Scan {
        /// Scan duration in seconds
        #[arg(short, long, default_value = "10")]
        duration: u64,
    },
    /// Connect to a KardioMobile device and explore GATT services
    Connect {
        /// Device name or address to connect to (optional, auto-detects KardioMobile)
        #[arg(short, long)]
        device: Option<String>,
    },
    /// Record ECG data from a KardioMobile device
    Record {
        /// Output file path
        #[arg(short, long, default_value = "ecg_recording.json")]
        output: String,
        /// Recording duration in seconds (0 = until Ctrl+C)
        #[arg(short, long, default_value = "30")]
        duration: u64,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();
    let cli = Cli::parse();

    match cli.command {
        Command::Scan { duration } => {
            ble::scanner::scan(Duration::from_secs(duration)).await?;
        }
        Command::Connect { device } => {
            ble::connection::connect_and_explore(device).await?;
        }
        Command::Record { output, duration } => {
            let dur = if duration == 0 {
                None
            } else {
                Some(Duration::from_secs(duration))
            };
            ble::connection::record_ecg(&output, dur).await?;
        }
    }

    Ok(())
}
