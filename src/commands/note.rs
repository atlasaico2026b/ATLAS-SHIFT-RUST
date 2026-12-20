//! Note command handlers for ATLAS SHIFT 2.0

use crate::models::Note;
use crate::database::Database;
use rusqlite::{Result, params};

/// Create a new note
pub fn create_note(db: &Database, title: String, description: Option<String>, responsible_person_id: Option<i64>) -> Result<i64> {
    let conn = db.connection();

    conn.execute(
        "INSERT INTO notes (title, description, responsible_person_id) VALUES (?1, ?2, ?3)",
        params![title, description, responsible_person_id],
    )?;

    Ok(conn.last_insert_rowid())
}

/// Get note by ID
pub fn get_note_by_id(db: &Database, id: i64) -> Result<Note> {
    let conn = db.connection();

    conn.query_row(
        "SELECT id, title, type_id, description, registration_date, action_date, \
              responsible_person_id, status, deadline_days, deadline_date, priority, \
              attached_files FROM notes WHERE id = ?1",
        params![id],
        |row| {
            Ok(Note {
                id: row.get(0)?,
                title: row.get::<_, String>(1)?,
                type_id: row.get(2)?,
                description: row.get(3)?,
                registration_date: row.get::<_, String>(4)?,
                action_date: row.get(5)?,
                responsible_person_id: row.get(6)?,
                status: row.get::<_, String>(7)?,
                deadline_days: row.get(8)?,
                deadline_date: row.get(9)?,
                priority: row.get(10)?,
                attached_files: row.get(11)?,
                created_at: None,
                updated_at: None,
            })
        },
    )
}

/// List notes
pub fn list_notes(db: &Database) -> Result<Vec<Note>> {
    let conn = db.connection();

    let mut stmt = conn.prepare(
        "SELECT id, title, type_id, description, registration_date, action_date, \
              responsible_person_id, status, deadline_days, deadline_date, priority, \
              attached_files FROM notes ORDER BY registration_date DESC"
    )?;

    let notes = stmt.query_map(params![], |row| {
        Ok(Note {
            id: row.get(0)?,
            title: row.get::<_, String>(1)?,
            type_id: row.get(2)?,
            description: row.get(3)?,
            registration_date: row.get::<_, String>(4)?,
            action_date: row.get(5)?,
            responsible_person_id: row.get(6)?,
            status: row.get::<_, String>(7)?,
            deadline_days: row.get(8)?,
            deadline_date: row.get(9)?,
            priority: row.get(10)?,
            attached_files: row.get(11)?,
            created_at: None,
            updated_at: None,
        })
    })?
    .collect::<Result<Vec<_>, _>>()?;

    Ok(notes)
}