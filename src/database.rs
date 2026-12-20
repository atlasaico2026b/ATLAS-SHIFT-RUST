//! Database module for ATLAS SHIFT 2.0
//!
//! SQLite database operations with Persian/RTL data support.

use rusqlite::{Connection, Result, params};
use std::path::Path;

/// Database connection and operations for ATLAS SHIFT 2.0
pub struct Database {
    conn: Connection,
}

impl Database {
    /// Initialize the database and create all tables
    pub fn initialize(db_path: &Path) -> Result<Self> {
        let conn = Connection::open(db_path)?;

        // Create all tables in a single SQL batch
        let sql = r#"
            CREATE TABLE IF NOT EXISTS employees (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                personnel_number TEXT UNIQUE NOT NULL,
                national_id TEXT UNIQUE,
                mobile TEXT,
                first_name TEXT NOT NULL,
                last_name TEXT NOT NULL,
                job_title TEXT,
                employment_type TEXT NOT NULL DEFAULT 'shift_work',
                base_location TEXT,
                assigned_location TEXT,
                status TEXT NOT NULL DEFAULT 'working',
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now')),
                notes TEXT,
                phonebook_id INTEGER,
                FOREIGN KEY (phonebook_id) REFERENCES phonebook_contacts(id)
            );

            CREATE TABLE IF NOT EXISTS phonebook_contacts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                personnel_number TEXT UNIQUE,
                national_id TEXT UNIQUE,
                mobile TEXT UNIQUE,
                full_name TEXT,
                linked_employee_id INTEGER,
                status TEXT DEFAULT 'pending',
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now')),
                notes TEXT
            );

            CREATE TABLE IF NOT EXISTS mission_types (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                description TEXT,
                color_code TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS missions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                mission_type_id INTEGER,
                description TEXT,
                start_date TEXT NOT NULL,
                end_date TEXT,
                location TEXT,
                responsible_person_id INTEGER,
                participants TEXT,
                priority TEXT,
                status TEXT DEFAULT 'pending',
                notes TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS leave_types (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                description TEXT,
                color_code TEXT,
                accrual_rules TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS leaves (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                employee_id INTEGER,
                leave_type_id INTEGER,
                start_date TEXT NOT NULL,
                end_date TEXT NOT NULL,
                registration_date TEXT,
                description TEXT,
                status TEXT NOT NULL DEFAULT 'pending_approval',
                reminder_days INTEGER,
                approved_at TEXT,
                approved_by INTEGER,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS vehicles (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                vehicle_type TEXT NOT NULL,
                organizational_plate TEXT,
                police_plate TEXT UNIQUE,
                status TEXT NOT NULL DEFAULT 'operational',
                current_location TEXT,
                current_odometer REAL DEFAULT 0,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS odometer_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                vehicle_id INTEGER,
                odometer_value REAL NOT NULL,
                recorded_date TEXT NOT NULL DEFAULT (datetime('now')),
                recorded_km INTEGER,
                notes TEXT,
                FOREIGN KEY (vehicle_id) REFERENCES vehicles(id)
            );

            CREATE TABLE IF NOT EXISTS service_records (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                vehicle_id INTEGER,
                service_type TEXT NOT NULL,
                date TEXT NOT NULL,
                odometer_at_service REAL,
                cost REAL,
                description TEXT,
                next_service_km REAL,
                next_service_date TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (vehicle_id) REFERENCES vehicles(id)
            );

            CREATE TABLE IF NOT EXISTS fuel_records (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                vehicle_id INTEGER,
                date TEXT NOT NULL,
                odometer_at_fuel REAL,
                amount REAL NOT NULL,
                cost REAL,
                description TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (vehicle_id) REFERENCES vehicles(id)
            );

            CREATE TABLE IF NOT EXISTS locations (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                parent_id INTEGER,
                level INTEGER NOT NULL DEFAULT 1,
                type TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (parent_id) REFERENCES locations(id)
            );

            CREATE TABLE IF NOT EXISTS sensor_types (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                description TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS gas_detectors (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                serial_code TEXT UNIQUE NOT NULL,
                name TEXT,
                status TEXT NOT NULL DEFAULT 'healthy',
                sensor_types TEXT,
                deployment_location TEXT,
                deployed_at TEXT,
                calibration_status TEXT DEFAULT 'not_calibrated',
                last_calibration_date TEXT,
                next_calibration_due TEXT,
                deployment_details TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS gas_detector_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                detector_id INTEGER,
                old_location TEXT,
                new_location TEXT,
                old_status TEXT,
                new_status TEXT,
                old_calibration_status TEXT,
                new_calibration_status TEXT,
                changed_at TEXT NOT NULL DEFAULT (datetime('now')),
                reason TEXT,
                FOREIGN KEY (detector_id) REFERENCES gas_detectors(id)
            );

            CREATE TABLE IF NOT EXISTS logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                entity_type TEXT NOT NULL,
                entity_id INTEGER NOT NULL,
                action_type TEXT NOT NULL,
                details TEXT,
                timestamp TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS note_types (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                description TEXT,
                color_code TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS notes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                type_id INTEGER,
                description TEXT,
                registration_date TEXT NOT NULL DEFAULT (datetime('now')),
                action_date TEXT,
                responsible_person_id INTEGER,
                status TEXT DEFAULT 'open',
                deadline_days INTEGER,
                deadline_date TEXT,
                priority TEXT,
                attached_files TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS notifications (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                entity_type TEXT NOT NULL,
                entity_id INTEGER NOT NULL,
                title TEXT NOT NULL,
                message TEXT NOT NULL,
                type TEXT NOT NULL,
                related_date TEXT,
                is_read BOOLEAN DEFAULT FALSE,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS menu_configurations (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                menu_name TEXT NOT NULL UNIQUE,
                display_name TEXT NOT NULL,
                is_active BOOLEAN DEFAULT TRUE,
                sort_order INTEGER DEFAULT 0,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS list_configurations (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                section_name TEXT NOT NULL,
                sort_field TEXT,
                sort_direction TEXT DEFAULT 'asc',
                filter_fields TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS dashboard_configurations (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                layout_config TEXT NOT NULL,
                theme TEXT DEFAULT 'default',
                is_active BOOLEAN DEFAULT TRUE,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );
        "#;

        conn.execute_batch(sql)?;

        Ok(Database { conn })
    }

    /// Get a read-only connection reference
    pub fn connection(&self) -> &Connection {
        &self.conn
    }
}

/// Initialize default data (menu configurations, etc.)
pub fn initialize_default_data(conn: &Connection) -> Result<()> {
    // Insert default main menus
    let menus = vec![
        ("dashboard", "داشبورد"),
        ("employees", "کارکنان"),
        ("missions", "مأموریت‌ها"),
        ("leaves", "مرخصی‌ها"),
        ("vehicles", "خودروها"),
        ("gas_detectors", "گازسنج‌ها"),
        ("notes", "یادداشت‌ها"),
        ("reports", "گزارشات"),
        ("settings", "تنظیمات"),
    ];

    for (name, display) in &menus {
        conn.execute(
            "INSERT OR IGNORE INTO menu_configurations (menu_name, display_name) VALUES (?1, ?2)",
            params![name, display],
        )?;
    }

    // Insert default sensor types
    let sensors = vec!["CO", "O2", "LEL", "H2S"];
    for sensor in &sensors {
        conn.execute(
            "INSERT OR IGNORE INTO sensor_types (name) VALUES (?1)",
            params![sensor],
        )?;
    }

    // Insert default leave types
    let leave_types = vec![
        ("vacation", "استحقاقی"),
        ("sick", "استعلاجی"),
        ("hourly", "ساعتی"),
        ("unpaid", "بدون حقوق"),
    ];
    for (name, desc) in &leave_types {
        conn.execute(
            "INSERT OR IGNORE INTO leave_types (name, description) VALUES (?1, ?2)",
            params![name, desc],
        )?;
    }

    // Insert default locations (Iran's 31 provinces + some sub-levels)
    let provinces = vec![
        ("تهران", 1, "zone"),
        ("اصفهان", 1, "zone"),
        ("شیراز", 1, "zone"),
        ("مشهد", 1, "zone"),
        ("أذربیجان شرقی", 1, "zone"),
        ("أذربیجان غربی", 1, "zone"),
        ("کردستان", 1, "zone"),
        ("کرمان", 1, "zone"),
        ("لرستان", 1, "zone"),
        ("گیلان", 1, "zone"),
        ("مازندران", 1, "zone"),
        ("همدران", 1, "zone"),
        ("بوشهر", 1, "zone"),
        ("کهکیلویه و بویراحمد", 1, "zone"),
        ("یزد", 1, "zone"),
        ("چهارمحالی و بختیاری", 1, "zone"),
        ("القوم", 1, "zone"),
        ("قزوین", 1, "zone"),
        ("قم", 1, "zone"),
        ("گلستان", 1, "zone"),
        ("البرز", 1, "zone"),
    ];

    for (name, level, typ) in &provinces {
        conn.execute(
            "INSERT OR IGNORE INTO locations (name, level, type) VALUES (?1, ?2, ?3)",
            params![name, level, typ],
        )?;
    }

    Ok(())
}