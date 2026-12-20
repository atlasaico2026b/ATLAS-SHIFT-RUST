//! Data models for ATLAS SHIFT 2.0
//!
//! Core domain objects that represent business entities.

use serde::{Deserialize, Serialize};

/// An employee in the ATLAS SHIFT system
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Employee {
    pub id: i64,
    pub personnel_number: String,
    pub national_id: Option<String>,
    pub mobile: Option<String>,
    pub first_name: String,
    pub last_name: String,
    pub job_title: Option<String>,
    pub employment_type: String,  // Stored as string in DB
    pub base_location: Option<String>,
    pub assigned_location: Option<String>,
    pub status: String,  // Stored as string in DB
    pub notes: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

impl Employee {
    pub fn new(personnel_number: String, first_name: String, last_name: String) -> Self {
        Employee {
            id: 0,
            personnel_number,
            national_id: None,
            mobile: None,
            first_name,
            last_name,
            job_title: None,
            employment_type: "shift_work".to_string(),
            base_location: None,
            assigned_location: None,
            status: "working".to_string(),
            notes: None,
            created_at: None,
            updated_at: None,
        }
    }
}

/// Employment type (shift work vs day work)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum EmploymentType {
    #[default]
    #[serde(rename = "shift_work")]
    ShiftWork,
    #[serde(rename = "day_work")]
    DayWork,
}

impl EmploymentType {
    pub fn as_str(&self) -> &'static str {
        match self {
            EmploymentType::ShiftWork => "shift_work",
            EmploymentType::DayWork => "day_work",
        }
    }
}

impl std::fmt::Display for EmploymentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EmploymentType::ShiftWork => write!(f, "شیفتی"),
            EmploymentType::DayWork => write!(f, "روزکار"),
        }
    }
}

impl From<String> for EmploymentType {
    fn from(s: String) -> Self {
        EmploymentType::from(s.as_str())
    }
}

impl From<&str> for EmploymentType {
    fn from(s: &str) -> Self {
        match s {
            "shift_work" | "شیفتی" => EmploymentType::ShiftWork,
            "day_work" | "روزکار" => EmploymentType::DayWork,
            _ => EmploymentType::default(),
        }
    }
}

/// Employee status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum EmployeeStatus {
    #[default]
    #[serde(rename = "working")]
    Working,
    #[serde(rename = "leave")]
    Leave,
    #[serde(rename = "sick")]
    Sick,
}

impl EmployeeStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            EmployeeStatus::Working => "working",
            EmployeeStatus::Leave => "leave",
            EmployeeStatus::Sick => "sick",
        }
    }
}

impl std::fmt::Display for EmployeeStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EmployeeStatus::Working => write!(f, "در حال کار"),
            EmployeeStatus::Leave => write!(f, "مرخصی"),
            EmployeeStatus::Sick => write!(f, "استعلاجی"),
        }
    }
}

impl From<String> for EmployeeStatus {
    fn from(s: String) -> Self {
        EmployeeStatus::from(s.as_str())
    }
}

impl From<&str> for EmployeeStatus {
    fn from(s: &str) -> Self {
        match s {
            "working" => EmployeeStatus::Working,
            "leave" => EmployeeStatus::Leave,
            "sick" => EmployeeStatus::Sick,
            _ => EmployeeStatus::default(),
        }
    }
}

/// Input for creating a new employee
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateEmployeeInput {
    pub personnel_number: String,
    pub national_id: Option<String>,
    pub mobile: Option<String>,
    pub first_name: String,
    pub last_name: String,
    pub job_title: Option<String>,
    pub employment_type: Option<EmploymentType>,
    pub base_location: Option<String>,
    pub assigned_location: Option<String>,
    pub notes: Option<String>,
}

/// Leave status types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LeaveStatus {
    #[default]
    #[serde(rename = "pending_approval")]
    PendingApproval,
    #[serde(rename = "draft")]
    Draft,
    #[serde(rename = "approved")]
    Approved,
    #[serde(rename = "rejected")]
    Rejected,
    #[serde(rename = "cancelled")]
    Cancelled,
}

impl std::fmt::Display for LeaveStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LeaveStatus::Draft => write!(f, "پیش‌نویس"),
            LeaveStatus::PendingApproval => write!(f, "در انتظار تأیید"),
            LeaveStatus::Approved => write!(f, "تأییدشده"),
            LeaveStatus::Rejected => write!(f, "ردشده"),
            LeaveStatus::Cancelled => write!(f, "لغوشده"),
        }
    }
}

impl From<String> for LeaveStatus {
    fn from(s: String) -> Self {
        LeaveStatus::from(s.as_str())
    }
}

impl From<&str> for LeaveStatus {
    fn from(s: &str) -> Self {
        match s {
            "draft" | "پیش‌نویس" => LeaveStatus::Draft,
            "pending_approval" => LeaveStatus::PendingApproval,
            "approved" => LeaveStatus::Approved,
            "rejected" => LeaveStatus::Rejected,
            "cancelled" => LeaveStatus::Cancelled,
            _ => LeaveStatus::default(),
        }
    }
}

/// Leave record - simplified version
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Leave {
    pub id: i64,
    pub employee_id: i64,
    pub leave_type_id: i64,
    pub start_date: String,
    pub end_date: String,
    pub registration_date: Option<String>,
    pub description: Option<String>,
    pub status: String,  // Stored as string in DB
    pub reminder_days: Option<i32>,
    pub approved_at: Option<String>,
    pub approved_by: Option<i64>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

/// Leave type configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaveType {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
}

/// Mission status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MissionStatus {
    #[default]
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "cancelled")]
    Cancelled,
}

impl From<String> for MissionStatus {
    fn from(s: String) -> Self {
        MissionStatus::from(s.as_str())
    }
}

impl From<&str> for MissionStatus {
    fn from(s: &str) -> Self {
        match s {
            "pending" => MissionStatus::Pending,
            "in_progress" => MissionStatus::InProgress,
            "completed" => MissionStatus::Completed,
            "cancelled" => MissionStatus::Cancelled,
            _ => MissionStatus::default(),
        }
    }
}

/// Mission record
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Mission {
    pub id: i64,
    pub title: String,
    pub mission_type_id: i64,
    pub description: Option<String>,
    pub start_date: String,
    pub end_date: Option<String>,
    pub location: Option<String>,
    pub responsible_person_id: Option<i64>,
    pub participants: Option<String>,  // JSON string
    pub priority: Option<String>,
    pub status: String,  // Stored as string
    pub notes: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

/// Vehicle operational status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum VehicleStatus {
    #[default]
    #[serde(rename = "operational")]
    Operational, // آماده به کار
    #[serde(rename = "in_service")]
    InService, // در سرویس
    #[serde(rename = "in_repair")]
    InRepair,  // در تعمیر
    #[serde(rename = "out_of_service")]
    OutOfService, // خارج از سرویس
}

impl std::fmt::Display for VehicleStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VehicleStatus::Operational => write!(f, "آماده به کار"),
            VehicleStatus::InService => write!(f, "در سرویس"),
            VehicleStatus::InRepair => write!(f, "در تعمیر"),
            VehicleStatus::OutOfService => write!(f, "خارج از سرویس"),
        }
    }
}

impl From<String> for VehicleStatus {
    fn from(s: String) -> Self {
        VehicleStatus::from(s.as_str())
    }
}

impl From<&str> for VehicleStatus {
    fn from(s: &str) -> Self {
        match s {
            "operational" => VehicleStatus::Operational,
            "in_service" => VehicleStatus::InService,
            "in_repair" => VehicleStatus::InRepair,
            "out_of_service" => VehicleStatus::OutOfService,
            _ => VehicleStatus::default(),
        }
    }
}

impl From<VehicleStatus> for String {
    fn from(s: VehicleStatus) -> Self {
        match s {
            VehicleStatus::Operational => "operational".to_string(),
            VehicleStatus::InService => "in_service".to_string(),
            VehicleStatus::InRepair => "in_repair".to_string(),
            VehicleStatus::OutOfService => "out_of_service".to_string(),
        }
    }
}

/// Vehicle record
#[derive(Debug, Clone, Serialize,Deserialize, Default)]
pub struct Vehicle {
    pub id: i64,
    pub vehicle_type: String,
    pub organizational_plate: Option<String>,
    pub police_plate: Option<String>,
    pub status: String,  // Stored as string in DB
    pub current_location: Option<String>,
    pub current_odometer: f64,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

impl Vehicle {
    pub fn new(vehicle_type: String) -> Self {
        Vehicle {
            id: 0,
            vehicle_type,
            organizational_plate: None,
            police_plate: None,
            status: "operational".to_string(),
            current_location: None,
            current_odometer: 0.0,
            created_at: None,
            updated_at: None,
        }
    }
}

/// Odometer entry for a vehicle
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OdometerEntry {
    pub id: i64,
    pub vehicle_id: i64,
    pub odometer_value: f64,
    pub recorded_date: String,
    pub recorded_km: Option<i64>,
    pub notes: Option<String>,
}

/// Gas detector status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GasDetectorStatus {
    #[default]
    #[serde(rename = "healthy")]
    Healthy,
    #[serde(rename = "calibration")]
    Calibration,
    #[serde(rename = "repair")]
    Repair,
    #[serde(rename = "out_of_service")]
    OutOfService,
}

/// Calibration status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CalibrationStatus {
    #[default]
    #[serde(rename = "not_calibrated")]
    NotCalibrated,
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "expired")]
    Expired,
}

/// Gas detector record
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GasDetector {
    pub id: i64,
    pub serial_code: String,
    pub name: Option<String>,
    pub status: String,  // Stored as string
    pub sensor_types: Option<Vec<String>>,  // JSON stored as string
    pub deployment_location: Option<String>,
    pub deployed_at: Option<String>,
    pub calibration_status: String,  // Stored as string
    pub last_calibration_date: Option<String>,
    pub next_calibration_due: Option<String>,
    pub deployment_details: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

/// Note status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum NoteStatus {
    #[default]
    #[serde(rename = "open")]
    Open,
    #[serde(rename = "pending_response")]
    PendingResponse,
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "cancelled")]
    Cancelled,
}

impl std::fmt::Display for NoteStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NoteStatus::Open => write!(f, "باز"),
            NoteStatus::PendingResponse => write!(f, "در انتظار پاسخ"),
            NoteStatus::InProgress => write!(f, "در حال اقدام"),
            NoteStatus::Completed => write!(f, "تکمیل"),
            NoteStatus::Cancelled => write!(f, "لغو شده"),
        }
    }
}

/// Note record (action item)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Note {
    pub id: i64,
    pub title: String,
    pub type_id: Option<i64>,
    pub description: Option<String>,
    pub registration_date: String,
    pub action_date: Option<String>,
    pub responsible_person_id: Option<i64>,
    pub status: String,  // Stored as string
    pub deadline_days: Option<i32>,
    pub deadline_date: Option<String>,
    pub priority: Option<String>,
    pub attached_files: Option<String>,  // JSON string
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

/// Notification type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum NotificationType {
    #[default]
    #[serde(rename = "info")]
    Info,
    #[serde(rename = "warning")]
    Warning,
    #[serde(rename = "reminder")]
    Reminder,
}

/// Notification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notification {
    pub id: i64,
    pub entity_type: String,
    pub entity_id: i64,
    pub title: String,
    pub message: String,
    pub notification_type: NotificationType,
    pub related_date: Option<String>,
    pub is_read: bool,
    pub created_at: Option<String>,
}