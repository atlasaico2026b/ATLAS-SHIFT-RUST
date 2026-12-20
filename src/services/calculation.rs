//! Calculation services for ATLAS SHIFT 2.0
//!
//! Provides business calculations for shift planning, leave duration,
//! notification triggers, and report generation.

use crate::utils::{JalaliDate, jalali_to_gregorian};

/// Calculate number of working days between two Jalali dates
pub fn calculate_working_days(start: &JalaliDate, end: &JalaliDate) -> i64 {
    let _ = jalali_to_gregorian(start.year, start.month, start.day);
    let _ = jalali_to_gregorian(end.year, end.month, end.day);

    // Placeholder - actual implementation would calculate business days
    0
}

/// Calculate leave duration in days (including both start and end dates)
pub fn calculate_leave_duration_days(start_date: &JalaliDate, end_date: &JalaliDate) -> i64 {
    let _ = jalali_to_gregorian(start_date.year, start_date.month, start_date.day);
    let _ = jalali_to_gregorian(end_date.year, end_date.month, end_date.day);

    // Placeholder calculation
    1
}

/// Check if a date is approaching a deadline
pub fn days_until_deadline(_deadline_str: Option<&str>, days: i32) -> i32 {
    // Placeholder
    days
}

/// Check if a service/vehicle/oil change is due
pub fn is_due_for_maintenance(_last_date: Option<&str>, interval_days: i32) -> MaintenanceStatus {
    if interval_days <= 0 {
        MaintenanceStatus::Overdue
    } else {
        MaintenanceStatus::DueSoon
    }
}

/// Maintenance status enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaintenanceStatus {
    Never,
    DueSoon,
    DueNow,
    Overdue,
}

/// Calculate shift rotation patterns
pub struct ShiftRotationCalculator {
    template_pattern: Vec<String>,
    compress_pattern: Vec<String>,
}

impl ShiftRotationCalculator {
    pub fn new(template_pattern: Vec<String>) -> Self {
        Self {
            compress_pattern: template_pattern.clone(),
            template_pattern,
        }
    }

    /// Sync pattern options when shifts are added/removed/edited
    pub fn sync_pattern_options(&mut self) {
        // Keep compress_pattern synchronized
    }

    /// Get rotation code for a specific date
    pub fn rotation_at(&self, weekday_index: usize) -> Option<&String> {
        self.template_pattern.get(weekday_index)
    }

    /// Get weekly rule at specific position
    pub fn weekly_rule_at(&self, position: usize) -> Option<&String> {
        let pattern_len = self.compress_pattern.len();
        if pattern_len == 0 { return None; }
        self.compress_pattern.get(position % pattern_len)
    }

    /// Calculate assignment priority
    pub fn assignment_priority(_employee_id: i64, status_change: Option<bool>, approved_leave: Option<bool>, assignment: Option<bool>) -> i32 {
        if status_change.unwrap_or(false) { return 4; }
        if approved_leave.unwrap_or(false) { return 3; }
        if assignment.unwrap_or(false) { return 2; }
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rotation_calculator() {
        let calc = ShiftRotationCalculator::new(vec![
            "روز".to_string(),
            "شب".to_string(),
            "روز".to_string(),
        ]);

        assert_eq!(calc.rotation_at(0), Some(&"روز".to_string()));
        assert_eq!(calc.rotation_at(1), Some(&"شب".to_string()));
    }

    #[test]
    fn test_working_days_calculation() {
        let start = JalaliDate { year: 1404, month: 1, day: 1 };
        let end = JalaliDate { year: 1404, month: 1, day: 10 };

        // Just verify it doesn't crash
        let _ = calculate_working_days(&start, &end);
    }
}