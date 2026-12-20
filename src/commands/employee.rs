//! Employee command handlers for ATLAS SHIFT 2.0

use crate::models::Employee;
use crate::database::Database;
use rusqlite::{Result, params};

/// Create a new employee
pub fn create_employee(db: &Database, input: crate::models::CreateEmployeeInput) -> Result<i64> {
    let conn = db.connection();

    let employment_type = input.employment_type
        .map(|t| t.to_string())
        .unwrap_or_else(|| "shift_work".to_string());

    conn.execute(
        "INSERT INTO employees (personnel_number, national_id, mobile, first_name, last_name, \
         job_title, employment_type, base_location, assigned_location, notes) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            input.personnel_number,
            input.national_id,
            input.mobile,
            input.first_name,
            input.last_name,
            input.job_title,
            employment_type,
            input.base_location,
            input.assigned_location,
            input.notes
        ],
    )?;

    Ok(conn.last_insert_rowid())
}

/// Get an employee by ID
pub fn get_employee_by_id(db: &Database, id: i64) -> Result<Employee> {
    let conn = db.connection();

    conn.query_row(
        "SELECT id, personnel_number, national_id, mobile, first_name, last_name, \
              job_title, employment_type, base_location, assigned_location, status, \
              notes, created_at, updated_at FROM employees WHERE id = ?1",
        params![id],
        |row| {
            Ok(Employee {
                id: row.get(0)?,
                personnel_number: row.get::<_, String>(1)?,
                national_id: row.get(2)?,
                mobile: row.get(3)?,
                first_name: row.get::<_, String>(4)?,
                last_name: row.get::<_, String>(5)?,
                job_title: row.get(6)?,
                employment_type: row.get::<_, String>(7)?,
                base_location: row.get(8)?,
                assigned_location: row.get(9)?,
                status: row.get::<_, String>(10)?,
                notes: row.get(11)?,
                created_at: row.get(12)?,
                updated_at: row.get(13)?,
            })
        },
    )
}

/// Delete an employee
pub fn delete_employee(db: &Database, id: i64) -> Result<()> {
    let conn = db.connection();
    conn.execute("DELETE FROM employees WHERE id = ?1", params![id])?;
    Ok(())
}

/// List all employees
pub fn list_employees(db: &Database) -> Result<Vec<Employee>> {
    let conn = db.connection();

    let mut stmt = conn.prepare(
        "SELECT id, personnel_number, national_id, mobile, first_name, last_name, \
              job_title, employment_type, base_location, assigned_location, status, \
              notes, created_at, updated_at FROM employees ORDER BY last_name, first_name"
    )?;

    let employees = stmt.query_map(params![], |row| {
        Ok(Employee {
            id: row.get(0)?,
            personnel_number: row.get::<_, String>(1)?,
            national_id: row.get(2)?,
            mobile: row.get(3)?,
            first_name: row.get::<_, String>(4)?,
            last_name: row.get::<_, String>(5)?,
            job_title: row.get(6)?,
            employment_type: row.get::<_, String>(7)?,
            base_location: row.get(8)?,
            assigned_location: row.get(9)?,
            status: row.get::<_, String>(10)?,
            notes: row.get(11)?,
            created_at: row.get(12)?,
            updated_at: row.get(13)?,
        })
    })?
    .collect::<Result<Vec<_>, _>>()?;

    Ok(employees)
}