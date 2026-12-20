//! Notification service for ATLAS SHIFT 2.0
//!
//! Generates notifications for various business events (vehicle service,
//! gas detector calibration, leave returns, etc.)

use crate::models::{Notification, NotificationType};

/// Notification priorities
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationPriority {
    Low,
    Normal,
    High,
    Critical,
}

/// Create a notification for a vehicle due for service
pub fn create_vehicle_service_notification(vehicle_id: i64, vehicle_name: &str, days_until_due: i32) -> Notification {
    let (title, message) = if days_until_due < 0 {
        (
            "سرویس خودرو منقضی شده".to_string(),
            format!("سرویس خودرو {} از {} روز پس گذشته است", vehicle_name, days_until_due.abs()),
        )
    } else if days_until_due == 0 {
        (
            "سرویس خودرو امروز نیاز است".to_string(),
            format!("سرویس خودرو {} امروز لازم است", vehicle_name),
        )
    } else {
        (
            "یادآوری سرویس خودرو".to_string(),
            format!("سرویس خودرو {} در {} روز آینده است", vehicle_name, days_until_due),
        )
    };

    Notification {
        id: 0,
        entity_type: "vehicle".to_string(),
        entity_id: vehicle_id,
        title,
        message,
        notification_type: NotificationType::Warning,
        related_date: None,
        is_read: false,
        created_at: None,
    }
}

/// Create a notification for a gas detector needing calibration
pub fn create_calibration_notification(detector_id: i64, detector_name: &str, days_until_due: i32) -> Notification {
    let (title, message) = if days_until_due < 0 {
        (
            "کالیبراسیون گازسنج منقضی شده".to_string(),
            format!("کالیبراسیون گازسنج {} از {} روز پس گذشته است", detector_name, days_until_due.abs()),
        )
    } else if days_until_due == 0 {
        (
            "کالیبراسیون گازسنج امروز لازم است".to_string(),
            format!("کالیبراسیون گازسنج {} امروز لازم است", detector_name),
        )
    } else {
        (
            "یادآوری کالیبراسیون".to_string(),
            format!("کالیبراسیون گازسنج {} در {} روز آینده است", detector_name, days_until_due),
        )
    };

    Notification {
        id: 0,
        entity_type: "gas_detector".to_string(),
        entity_id: detector_id,
        title,
        message,
        notification_type: NotificationType::Reminder,
        related_date: None,
        is_read: false,
        created_at: None,
    }
}

/// Create a notification for leave return
pub fn create_leave_return_notification(leave_id: i64, employee_name: &str, return_date: &str, days_remaining: i32) -> Notification {
    let (title, message) = if days_remaining < 0 {
        (
            "تاریخ بازگشت کارمند فراموش شده".to_string(),
            format!("{} مورد { } روز پس از بازگشت مرخصی بوده است", employee_name, days_remaining.abs()),
        )
    } else if days_remaining == 0 {
        (
            "کارمند امروز بازگشت".to_string(),
            format!("{} امروز بازگشت از مرخصی است", employee_name),
        )
    } else {
        (
            "یادآوری بازگشت کارمند".to_string(),
            format!("{} در {} روز آینده بازگشت می‌کند", employee_name, days_remaining),
        )
    };

    Notification {
        id: 0,
        entity_type: "leave".to_string(),
        entity_id: leave_id,
        title,
        message,
        notification_type: NotificationType::Info,
        related_date: Some(return_date.to_string()),
        is_read: false,
        created_at: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vehicle_service_notification() {
        let note = create_vehicle_service_notification(1, "سواری‌ام", 5);
        assert_eq!(note.entity_type, "vehicle");
        assert_eq!(note.entity_id, 1);
        assert_eq!(note.notification_type, NotificationType::Warning);
    }

    #[test]
    fn test_overdue_calibration_notification() {
        let note = create_calibration_notification(2, "گازسنج ۱", -3);
        assert!(note.message.contains("پس گذشته"));
    }
}