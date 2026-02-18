use chrono::Utc;
use serde::Serialize;
use std::fs;

/// Accumulates raw BLE notification data and parses ECG samples
pub struct EcgAccumulator {
    /// Raw bytes received from BLE notifications
    raw_packets: Vec<Vec<u8>>,
    /// Parsed int16 samples (primary interpretation)
    samples_i16: Vec<i16>,
    /// Raw string data (if device sends UTF-8)
    string_data: Vec<String>,
    /// Total bytes received
    total_bytes: usize,
}

impl EcgAccumulator {
    pub fn new() -> Self {
        Self {
            raw_packets: Vec::new(),
            samples_i16: Vec::new(),
            string_data: Vec::new(),
            total_bytes: 0,
        }
    }

    /// Push raw BLE notification data
    pub fn push_raw(&mut self, data: &[u8]) {
        self.total_bytes += data.len();
        self.raw_packets.push(data.to_vec());

        // Try UTF-8 string interpretation (KardiaIO sends data as strings)
        if let Ok(s) = std::str::from_utf8(data) {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                self.string_data.push(trimmed.to_string());
            }
        }

        // Try int16 LE interpretation (common for raw ECG BLE devices)
        if data.len() >= 2 {
            for chunk in data.chunks_exact(2) {
                let sample = i16::from_le_bytes([chunk[0], chunk[1]]);
                self.samples_i16.push(sample);
            }
        }
    }

    pub fn sample_count(&self) -> usize {
        self.samples_i16.len()
    }

    pub fn byte_count(&self) -> usize {
        self.total_bytes
    }

    /// Write all collected data to a JSON file
    pub fn write_json(&self, path: &str) -> anyhow::Result<()> {
        let recording = EcgRecording {
            timestamp: Utc::now().to_rfc3339(),
            total_bytes: self.total_bytes,
            packet_count: self.raw_packets.len(),
            frequency: 300, // KardioMobile 6L standard
            samples_i16: &self.samples_i16,
            string_data: &self.string_data,
            raw_packets_hex: self
                .raw_packets
                .iter()
                .map(|p| p.iter().map(|b| format!("{:02X}", b)).collect::<Vec<_>>().join(" "))
                .collect(),
        };

        let json = serde_json::to_string_pretty(&recording)?;
        fs::write(path, &json)?;
        println!("Wrote {} bytes to {}", json.len(), path);
        Ok(())
    }
}

#[derive(Serialize)]
struct EcgRecording<'a> {
    timestamp: String,
    total_bytes: usize,
    packet_count: usize,
    frequency: u16,
    samples_i16: &'a [i16],
    string_data: &'a [String],
    raw_packets_hex: Vec<String>,
}
