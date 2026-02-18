use std::fs::File;
use std::io::Write;

/// ATC file signature: "ALIVE\0\0\0"
const ATC_SIGNATURE: [u8; 8] = [b'A', b'L', b'I', b'V', b'E', 0, 0, 0];
const ATC_VERSION: u32 = 3;

/// Write ECG data to ATC file format (Alive File Format Specification)
///
/// File structure:
///   [8 bytes] Signature: "ALIVE\0\0\0"
///   [4 bytes] Version: uint32 LE
///   [blocks...]
///
/// Each block:
///   [4 bytes] Block ID (e.g., "fmt ", "ecg ", "ecg2", ...)
///   [4 bytes] Data length: uint32 LE
///   [N bytes] Block data
///   [4 bytes] Checksum: uint32 LE (sum of block header + data bytes)
pub struct AtcWriter {
    buf: Vec<u8>,
}

impl AtcWriter {
    pub fn new() -> Self {
        let mut buf = Vec::new();
        buf.extend_from_slice(&ATC_SIGNATURE);
        buf.extend_from_slice(&ATC_VERSION.to_le_bytes());
        Self { buf }
    }

    /// Write the format block
    /// - frequency: sample rate in Hz (e.g., 300)
    /// - resolution: amplitude resolution in nanovolts per LSB
    /// - mains_60hz: true for 60 Hz mains, false for 50 Hz
    pub fn write_fmt(&mut self, frequency: u16, resolution: u16, mains_60hz: bool) {
        let flags: u8 = if mains_60hz { 2 } else { 0 };
        let data = [
            0u8,                            // format
            frequency.to_le_bytes()[0],
            frequency.to_le_bytes()[1],
            resolution.to_le_bytes()[0],
            resolution.to_le_bytes()[1],
            flags,                          // flags
            0, 0,                           // reserved
        ];
        self.write_block(b"fmt ", &data);
    }

    /// Write an ECG lead block
    /// - block_id: "ecg " for lead I, "ecg2" for II, etc.
    /// - samples: int16 samples
    pub fn write_ecg_lead(&mut self, block_id: &[u8; 4], samples: &[i16]) {
        let data: Vec<u8> = samples
            .iter()
            .flat_map(|s| s.to_le_bytes())
            .collect();
        self.write_block(block_id, &data);
    }

    /// Write 6-lead ECG data
    pub fn write_6_lead(
        &mut self,
        lead_i: &[i16],
        lead_ii: &[i16],
        lead_iii: &[i16],
        avr: &[i16],
        avl: &[i16],
        avf: &[i16],
    ) {
        self.write_ecg_lead(b"ecg ", lead_i);
        self.write_ecg_lead(b"ecg2", lead_ii);
        self.write_ecg_lead(b"ecg3", lead_iii);
        self.write_ecg_lead(b"ecg4", avr);
        self.write_ecg_lead(b"ecg5", avl);
        self.write_ecg_lead(b"ecg6", avf);
    }

    /// Write a generic block with checksum
    fn write_block(&mut self, block_id: &[u8; 4], data: &[u8]) {
        let length = data.len() as u32;

        // Block header + data (for checksum calculation)
        let mut block_bytes = Vec::with_capacity(8 + data.len());
        block_bytes.extend_from_slice(block_id);
        block_bytes.extend_from_slice(&length.to_le_bytes());
        block_bytes.extend_from_slice(data);

        // Checksum: sum of all bytes in block header + data
        let checksum: u32 = block_bytes.iter().map(|&b| b as u32).sum();

        self.buf.extend_from_slice(&block_bytes);
        self.buf.extend_from_slice(&checksum.to_le_bytes());
    }

    /// Write the ATC file to disk
    pub fn save(&self, path: &str) -> anyhow::Result<()> {
        let mut file = File::create(path)?;
        file.write_all(&self.buf)?;
        println!("Wrote {} bytes to {}", self.buf.len(), path);
        Ok(())
    }

    /// Get the raw ATC bytes
    pub fn as_bytes(&self) -> &[u8] {
        &self.buf
    }
}
