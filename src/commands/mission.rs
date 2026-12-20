//! Mission command handlers for ATLAS SHIFT 2.0

use crate::models::Mission;
use crate::database::Database;
use rusqlite::{Result, params};

/// Create a new mission
pub fn create_mission(db: &Database, title: String, mission_type_id: i64, description: Option<String>) -> Result<i64> {
    let conn = db.connection();

    conn.execute(
        "INSERT INTO missions (title, mission_type_id, description) VALUES (?1, ?2, ?3)",
        params![title, mission_type_id, description],
    )?;

    Ok(conn.last_insert_rowid())
}

/// Get mission by ID
pub fn get_mission_by_id(db: &Database, id: i64) -> Result<Mission> {
    let conn = db.connection();

    conn.query_row(
        "SELECT id, title, mission_type_id, description, start_date, end_date, location, \
              responsible_person_id, participants, priority, status FROM missions WHERE id = ?1",
        params![id],
        |row| {
            Ok(Mission {
                id: row.get(0)?,
                title: row.get::<_, String>(1)?,
                mission_type_id: row.get(2)?,
                description: row.get(3)?,
                start_date: row.get::<_, String>(4)?,
                end_date: row.get(5)?,
                location: row.get(6)?,
                responsible_person_id: row.get(7)?,
                participants: row.get(8)?,
                priority: row.get(9)?,
                status: row.get::<_, String>(10)?,
                notes: None,
                created_at: None,
                updated_at: None,
            })
        },
    )
}

/// List missions
pub fn list_missions(db: &Database) -> Result<Vec<Mission>> {
    let conn = db.connection();

    let mut stmt = conn.prepare(
        "SELECT id, title, mission_type_id, description, start_date, end_date, location, \
              responsible_person_id, participants, priority, status FROM missions ORDER BY start_date DESC"
    )?;

    let missions = stmt.query_map(params![], |row| {
        Ok(Mission {
            id: row.get(0)?,
            title: row.get::<_, String>(1)?,
            mission_type_id: row.get(2)?,
            description: row.get(3)?,
            start_date: row.get::<_, String>(4)?,
            end_date: row.get(5)?,
            location: row.get(6)?,
            responsible_person_id: row.get(7)?,
            participants: row.get(8)?,
            priority: row.get(9)?,
            status: row.get::<_, String>(10)?,
            notes: None,
            created_at: None,
            updated_at: None,
        })
    })?
    .collect::<Result<Vec<_>, _>>()?;

    Ok(missions)
}