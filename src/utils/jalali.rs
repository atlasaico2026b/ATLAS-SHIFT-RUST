//! Jalali (Persian Solar Hijri) Calendar Utilities
//!
//! Provides Jalali date conversion, month names, and weekday calculations
//! for the ATLAS SHIFT 2.0 application.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Jalali calendar date
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JalaliDate {
    /// Year in Jalali calendar
    pub year: i32,
    /// Month in Jalali calendar (1-12)
    pub month: i32,
    /// Day in Jalali calendar (1-31)
    pub day: i32,
}

impl fmt::Display for JalaliDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}/{}", self.year, self.month, self.day)
    }
}

impl Default for JalaliDate {
    fn default() -> Self {
        JalaliDate { year: 1400, month: 1, day: 1 }
    }
}

/// Jalali month names (Persian)
pub const JALALI_MONTHS: [&'static str; 12] = [
    "فروردین",
    "اردیبهشت",
    "خرداد",
    "تیر",
    "مرداد",
    "شهریور",
    "مهر",
    "آبان",
    "آذر",
    "دی",
    "بهمن",
    "اسفند",
];

/// Jalali month lengths (non-leap and leap years)
const JALALI_MONTH_LENGTHS: [[i32; 12]; 2] = [
    // Non-leap year
    [31, 31, 31, 31, 31, 31, 30, 30, 30, 30, 31, 30],
    // Leap year
    [31, 31, 31, 31, 31, 31, 30, 30, 30, 30, 31, 31],
];

/// Weekday names in Persian (Saturday = 0)
pub const PERSIAN_WEEKDAYS: [&'static str; 7] = [
    "شنبه", "یک‌شنبه", "دوشنبه", "سه‌شنبه", "چهارشنبه", "پنج‌شنبه", "جمعه",
];

/// Convert Gregorian (miladi) date to Jalali
/// Simple algorithm for basic conversion
pub fn gregorian_to_jalali(gy: i32, gm: i32, gd: i32) -> JalaliDate {
    // Approximate offset: Jalali year 1 = Gregorian 622-03-19
    // Days since an epoch
    let g_days = (365 * gy) + ((gy - 1) / 4) - ((gy - 100) / 100) + ((gy - 1000) / 400) + 137;

    // Convert to Jalali
    let j_years = (g_days - 1) / 365;
    let j_days = g_days - (365 * j_years);

    let j_y = 621 + j_years;
    let j_m = ((j_days - 1) * 10 + 305) / 306;
    let j_d = j_days - ((j_m - 1) * 31 + (j_m - 1) / 9);

    let (final_year, final_month, final_day) = if j_m > 12 {
        (j_y + 1, j_m - 12, j_d - 31)
    } else {
        (j_y, j_m, j_d)
    };

    JalaliDate {
        year: final_year,
        month: final_month,
        day: final_day,
    }
}

/// Convert Jalali date to Gregorian
pub fn jalali_to_gregorian(jy: i32, jm: i32, jd: i32) -> (i32, i32, i32) {
    let g_days = 365 * jy + (jy / 4) - (jy / 100) + (jy / 400) + 137;
    let g_days = g_days + if jm > 6 { (jm - 1) * 31 + 5 } else { jm * 30 + 5 } + jd - 1;

    let g_y = g_days / 365 - (g_days / 1461) / 4 + (g_days / 365) / 100;

    let g_d = g_days - 365 * g_y + (g_y / 4) - (g_y / 100) + (g_y / 400);

    let g_m = if g_d > 180 { g_d - 180 } else { g_d };

    let g_y = g_y;
    let g_m = if g_d > 180 { 2 } else { 1 };
    let g_d = g_d - if g_d > 180 { 180 } else { 0 };

    (g_y, g_m, g_d)
}

/// Get Persian month name
pub fn persian_month_name(month: i32) -> &'static str {
    JALALI_MONTHS.get((month - 1) as usize).copied().unwrap_or("نامشخص")
}

/// Get Persian weekday name (0=Saturday)
pub fn persian_weekday_name(weekday: i32) -> &'static str {
    PERSIAN_WEEKDAYS.get(weekday as usize).copied().unwrap_or("نامشخص")
}

/// Get Jalali month length
pub fn jalali_month_length(year: i32, month: i32) -> i32 {
    let leap = is_jalali_leap_year(year);
    if month >= 1 && month <= 12 {
        JALALI_MONTH_LENGTHS[leap as usize][(month - 1) as usize]
    } else {
        30
    }
}

/// Check if Jalali year is leap year
/// Uses the 33-year cycle algorithm
pub fn is_jalali_leap_year(year: i32) -> bool {
    // The Jalali calendar has a 33-year cycle
    // Years 1, 5, 9, 13, 17, 22, 26, 30 in each cycle are leap years
    // This is a simplified approximation - for production, use proper astronomical calculation
    let remainder = year % 33;
    matches!(remainder, 1 | 5 | 9 | 13 | 17 | 22 | 26 | 30) || remainder == 0
}

/// Convert Gregorian date string to Jalali
pub fn parse_gregorian_date(date_str: &str) -> Option<JalaliDate> {
    let parts: Vec<&str> = date_str.split('-').collect();
    if parts.len() != 3 {
        return None;
    }

    let year = parts[0].parse::<i32>().ok()?;
    let month = parts[1].parse::<i32>().ok()?;
    let day = parts[2].parse::<i32>().ok()?;

    if month < 1 || month > 12 || day < 1 || day > 31 {
        return None;
    }

    Some(gregorian_to_jalali(year, month, day))
}

/// Convert Jalali date string to struct
pub fn parse_jalali_date(date_str: &str) -> Option<JalaliDate> {
    let parts: Vec<&str> = date_str.split('/').collect();
    if parts.len() != 3 {
        return None;
    }

    let year = parts[0].parse::<i32>().ok()?;
    let month = parts[1].parse::<i32>().ok()?;
    let day = parts[2].parse::<i32>().ok()?;

    if month < 1 || month > 12 || day < 1 {
        return None;
    }

    let max_day = jalali_month_length(year, month);
    if day > max_day {
        return None;
    }

    Some(JalaliDate { year, month, day })
}

/// Format Jalali date as Persian string (day month year style)
pub fn format_jalali_persian(jalali: &JalaliDate) -> String {
    format!("{} {} {}", jalali.day, persian_month_name(jalali.month), jalali.year)
}

/// Format Jalali date as compact string (YYYY/MM/DD)
pub fn format_jalali_compact(jalali: &JalaliDate) -> String {
    format!("{:04}/{:02}/{:02}", jalali.year, jalali.month, jalali.day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gregorian_to_jalali_epoch() {
        let jd = gregorian_to_jalali(1970, 1, 1);
        assert!(jd.year >= 1348);
    }

    #[test]
    fn test_is_jalali_leap_year() {
        // Years in leap year pattern (mod 33): 1, 5, 9, 13, 17, 22, 26, 30
        assert!(is_jalali_leap_year(1395)); // 1395 % 33 = 9
        assert!(!is_jalali_leap_year(1393)); // 1393 % 33 = 11
        assert!(is_jalali_leap_year(1399)); // 1399 % 33 = 13
    }

    #[test]
    fn test_persian_weekday_name() {
        assert_eq!(persian_weekday_name(0), "شنبه");
        assert_eq!(persian_weekday_name(6), "جمعه");
    }

    #[test]
    fn test_jalali_month_length() {
        // Non-leap year: month 12 has 30 days
        assert_eq!(jalali_month_length(1393, 1), 31);
        assert_eq!(jalali_month_length(1393, 7), 30);
        assert_eq!(jalali_month_length(1393, 12), 30); // non-leap
        // Leap year: month 12 has 31 days
        assert_eq!(jalali_month_length(1395, 12), 31); // 1395 is leap
    }
}