//! Vehicle command handlers for ATLAS SHIFT 2.0

use crate::models::{Vehicle, OdometerEntry};
use crate::database::Database;
use rusqlite::{Result, params};

/// Create a new vehicle
pub fn create_vehicle(db: &Database, vehicle_type: String) -> Result<i64> {
    let conn = db.connection();

    conn.execute(
        "INSERT INTO vehicles (vehicle_type) VALUES (?1)",
        params![vehicle_type],
    )?;

    Ok(conn.last_insert_rowid())
}

/// Get vehicle by ID
pub fn get_vehicle_by_id(db: &Database, id: i64) -> Result<Vehicle> {
    let conn = db.connection();

    conn.query_row(
        "SELECT id, vehicle_type, organizational_plate, police_plate, status, current_location, current_odometer \
         FROM vehicles WHERE id = ?1",
        params![id],
        |row| {
            Ok(Vehicle {
                id: row.get(0)?,
                vehicle_type: row.get(1)?,
                organizational_plate: row.get(2)?,
                police_plate: row.get(3)?,
                status: row.get(4)?,
                current_location: row.get(5)?,
                current_odometer: row.get(6)?,
                created_at: None,
                updated_at: None,
            })
        },
    )
}

/// Record odometer reading
pub fn record_odometer(db: &Database, vehicle_id: i64, value: f64) -> Result<OdometerEntry> {
    let conn = db.connection();

    conn.execute(
        "INSERT INTO odometer_history (vehicle_id, odometer_value, recorded_km) VALUES (?1, ?2, ?3)",
        params![vehicle_id, value, Some(value as i64)],
    )?;

    // Update current odometer
    conn.execute(
        "UPDATE vehicles SET current_odometer = ?1, updated_at = datetime('now') WHERE id = ?2",
        params![value, vehicle_id],
    )?;

    let last_id = conn.last_insert_rowid();

    get_odometer_entry(db, last_id)
}

/// Get odometer entry
pub fn get_odometer_entry(db: &Database, id: i64) -> Result<OdometerEntry> {
    let conn = db.connection();

    conn.query_row(
        "SELECT id, vehicle_id, odometer_value, recorded_date, recorded_km, notes FROM odometer_history WHERE id = ?1",
        params![id],
        |row| {
            Ok(OdometerEntry {
                id: row.get(0)?,
                vehicle_id: row.get(1)?,
                odometer_value: row.get(2)?,
                recorded_date: row.get(3)?,
                recorded_km: row.get(4)?,
                notes: row.get(5)?,
            })
        },
    )
}

/// List vehicles
pub fn list_vehicles(db: &Database) -> Result<Vec<Vehicle>> {
    let conn = db.connection();

    let mut stmt = conn.prepare(
        "SELECT id, vehicle_type, organizational_plate, police_plate, status, current_location, current_odometer \
         FROM vehicles ORDER BY vehicle_type"
    )?;

    let vehicles = stmt.query_map(params![], |row| {
        Ok(Vehicle {
            id: row.get(0)?,
            vehicle_type: row.get(1)?,
            organizational_plate: row.get(2)?,
            police_plate: row.get(3)?,
            status: row.get(4)?,
            current_location: row.get(5)?,
            current_odometer: row.get(6)?,
            created_at: None,
            updated_at: None,
        })
    })?
    .collect::<Result<Vec<_>, _>>()?;

    Ok(vehicles)
}