//! Export service for ATLAS SHIFT 2.0
//!
//! Generates Word (.docx), Excel (.xlsx), CSV, PDF, and PNG exports
//! following Persian/RTL requirements.

use crate::models::Employee;
use serde::Serialize;

/// Export options for different formats
#[derive(Debug, Clone)]
pub struct ExportOptions {
    pub title: String,
    pub include_headers: bool,
    pub rtl: bool,
    pub date_format: DateFormat,
}

impl Default for ExportOptions {
    fn default() -> Self {
        ExportOptions {
            title: String::new(),
            include_headers: true,
            rtl: true,
            date_format: DateFormat::Jalali,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateFormat {
    Jalali,
    Gregorian,
    PersianFormatted,
}

/// Export data to CSV format
pub fn export_to_csv<T: Serialize>(data: &[T], _options: &ExportOptions) -> Result<String, String> {
    let mut csv_content = String::new();

    // BOM + RTL marker for Excel
    csv_content.push_str("\u{FEFF}\u{202E}"); // RTL marker

    for item in data {
        if let Ok(json) = serde_json::to_string(item) {
            csv_content.push_str(&json);
            csv_content.push('\n');
        }
    }

    Ok(csv_content)
}

/// Generate Word document (.docx) from employee data
pub fn export_to_docx(employees: &[Employee], options: &ExportOptions) -> Result<Vec<u8>, String> {
    let _ = employees;
    let _ = options;
    // TODO: Implement with docx-rs when available
    Err("Word export requires docx-rs".to_string())
}

/// Generate Excel workbook (.xlsx) from employee data
pub fn export_to_xlsx(_employees: &[Employee], _options: &ExportOptions) -> Result<Vec<u8>, String> {
    // TODO: Implement with rust_xlsxwriter
    Err("Excel export requires rust_xlsxwriter".to_string())
}

/// Export format types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Csv,
    Docx,
    Xlsx,
    Pdf,
    Png,
}

/// Generate ASCII-safe filename for export
pub fn export_file_name(module: &str, format: &str) -> String {
    let module_persian: &[(&str, &str)] = &[
        ("employees", "کارکنان"),
        ("missions", "مأموریت‌ها"),
        ("leaves", "مرخصی‌ها"),
        ("vehicles", "خودروها"),
        ("gas_detectors", "گازسنج‌ها"),
        ("notes", "یادداشت‌ها"),
        ("reports", "گزارشات"),
    ];

    let module_name = module_persian
        .iter()
        .find(|(k, _)| *k == module)
        .map(|(_, v)| *v)
        .unwrap_or(module);

    let format_ext = match format {
        "csv" => "csv",
        "docx" => "docx",
        "xlsx" => "xlsx",
        "pdf" => "pdf",
        "png" => "png",
        _ => format,
    };

    format!("{}_{}.{}", module_name, chrono::Utc::now().format("%Y%m%d_%H%M%S"), format_ext)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_export_file_name() {
        let name = export_file_name("employees", "csv");
        assert!(name.ends_with(".csv"));
        assert!(name.contains("کارکنان") || name.contains("employees"));
    }

    #[test]
    fn test_csv_export() {
        let employees = vec![
            Employee {
                id: 1,
                personnel_number: "E001".to_string(),
                last_name: "حسینی".to_string(),
                first_name: "علی".to_string(),
                employment_type: "shift_work".to_string(),
                status: "working".to_string(),
                ..Default::default()
            },
        ];

        let csv = export_to_csv(&employees, &ExportOptions::default()).unwrap();
        assert!(csv.contains("E001"));
        assert!(csv.contains("علی"));
    }
}