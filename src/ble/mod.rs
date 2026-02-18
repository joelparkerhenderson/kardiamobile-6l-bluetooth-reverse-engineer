pub mod connection;
pub mod scanner;

use uuid::Uuid;

/// KardioMobile BLE Service UUID (from KardiaIO reference)
pub const KARDIA_SERVICE_UUID: Uuid =
    uuid::uuid!("713D0000-503E-4C75-BA94-3148F18D941E");

/// KardioMobile EKG Data Characteristic UUID
pub const KARDIA_EKG_CHAR_UUID: Uuid =
    uuid::uuid!("713D0002-503E-4C75-BA94-3148F18D941E");

/// Known device name prefixes for KardioMobile devices
pub const KARDIA_NAME_PREFIXES: &[&str] = &["Kardia", "AliveCor", "AC-", "KM6L"];

/// Check if a device name looks like a KardioMobile
pub fn is_kardia_name(name: &str) -> bool {
    KARDIA_NAME_PREFIXES.iter().any(|prefix| name.contains(prefix))
}
