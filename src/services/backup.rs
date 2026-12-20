//! Backup service for ATLAS SHIFT 2.0
//!
//! Provides import/export/backup/restore functionality for data portability.

use serde::Serialize;

/// Backup/restore configuration
#[derive(Debug, Clone)]
pub struct BackupConfig {
    pub include_attachments: bool,
    pub compress: bool,
    pub format: BackupFormat,
}

impl Default for BackupConfig {
    fn default() -> Self {
        BackupConfig {
            include_attachments: true,
            compress: false,
            format: BackupFormat::Json,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackupFormat {
    Json,
    Csv,
}

/// Create a scoped backup for a specific section
pub fn create_section_backup<T: Serialize>(data: &[T], section: &str) -> Result<String, String> {
    let backup = serde_json::json!({
        "scope": section,
        "version": "2.0",
        "exported_at": chrono::Utc::now().to_rfc3339(),
        "data": data
    });

    serde_json::to_string_pretty(&backup)
        .map_err(|e| format!("Failed to serialize backup: {}", e))
}

/// Restore data from a scoped backup
pub fn restore_section_backup(json: &str) -> Result<serde_json::Value, String> {
    serde_json::from_str(json)
        .map_err(|e| format!("Failed to parse backup: {}", e))
}

/// Create full database backup
pub fn create_full_backup(data: &serde_json::Value) -> Result<String, String> {
    let backup = serde_json::json!({
        "full_backup": true,
        "version": "2.0",
        "exported_at": chrono::Utc::now().to_rfc3339(),
        "data": data
    });

    serde_json::to_string_pretty(&backup)
        .map_err(|e| format!("Failed to serialize full backup: {}", e))
}

/// Export section backup for a specific module
pub fn export_section_backup(section: &str, data: &serde_json::Value) -> Result<String, String> {
    create_section_backup(&[data], section)
}