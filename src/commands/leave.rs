//! Leave command handlers for ATLAS SHIFT 2.0

use crate::models::Leave;
use crate::database::Database;
use rusqlite::{Result, params};

/// Create a new leave record
pub fn create_leave(db: &Database, employee_id: i64, leave_type_id: i64, start_date: String, end_date: String) -> Result<i64> {
    let conn = db.connection();

    conn.execute(
        "INSERT INTO leaves (employee_id, leave_type_id, start_date, end_date) VALUES (?1, ?2, ?3, ?4)",
        params![employee_id, leave_type_id, start_date, end_date],
    )?;

    Ok(conn.last_insert_rowid())
}

/// Get leave by ID
pub fn get_leave_by_id(db: &Database, id: i64) -> Result<Leave> {
    let conn = db.connection();

    conn.query_row(
        "SELECT id, employee_id, leave_type_id, start_date, end_date, registration_date, \
              description, status, reminder_days, approved_at, approved_by FROM leaves WHERE id = ?1",
        params![id],
        |row| {
            Ok(Leave {
                id: row.get(0)?,
                employee_id: row.get(1)?,
                leave_type_id: row.get(2)?,
                start_date: row.get::<_, String>(3)?,
                end_date: row.get::<_, String>(4)?,
                registration_date: row.get(5)?,
                description: row.get(6)?,
                status: row.get::<_, String>(7)?,
                reminder_days: row.get(8)?,
                approved_at: row.get(9)?,
                approved_by: row.get(10)?,
                created_at: None,
                updated_at: None,
            })
        },
    )
}

/// Update leave status
pub fn update_leave_status(db: &Database, id: i64, status: String) -> Result<()> {
    let conn = db.connection();
    conn.execute(
        "UPDATE leaves SET status = ?1, updated_at = datetime('now') WHERE id = ?2",
        params![status, id],
    )?;
    Ok(())
}

/// List leaves for employee
pub fn list_leaves_for_employee(db: &Database, employee_id: i64) -> Result<Vec<Leave>> {
    let conn = db.connection();

    let mut stmt = conn.prepare(
        "SELECT id, employee_id, leave_type_id, start_date, end_date, registration_date, \
              description, status, reminder_days, approved_at, approved_by \
              FROM leaves WHERE employee_id = ?1 ORDER BY start_date DESC"
    )?;

    let leaves = stmt.query_map(params![employee_id], |row| {
        Ok(Leave {
            id: row.get(0)?,
            employee_id: row.get(1)?,
            leave_type_id: row.get(2)?,
            start_date: row.get::<_, String>(3)?,
            end_date: row.get::<_, String>(4)?,
            registration_date: row.get(5)?,
            description: row.get(6)?,
            status: row.get::<_, String>(7)?,
            reminder_days: row.get(8)?,
            approved_at: row.get(9)?,
            approved_by: row.get(10)?,
            created_at: None,
            updated_at: None,
        })
    })?
    .collect::<Result<Vec<_>, _>>()?;

    Ok(leaves)
}