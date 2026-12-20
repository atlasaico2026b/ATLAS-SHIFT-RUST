//! ATLAS SHIFT 2.0 - Core Library
//!
//! Persian (RTL) offline-first HR operations application for shift workers.
//! Manages employees, 12-hour day/night shifts, missions, leave, vehicles,
//! gas detectors, notes/actions, reports, and settings.

pub mod models;
pub mod commands;
pub mod database;
pub mod services;
pub mod utils;

pub use models::*;
pub use database::*;
pub use services::*;
pub use utils::*;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Global application state
lazy_static::lazy_static! {
    static ref APP_STATE: Arc<Mutex<Option<Database>>> = Arc::new(Mutex::new(None));
}

/// Run the Tauri application (Tauri mode)
#[cfg(feature = "tauri")]
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize the database path
    let db_path = get_database_path()?;

    // Initialize database
    let db = database::Database::initialize(&db_path)?;

    // Store in global state
    *APP_STATE.lock().unwrap() = Some(db);

    // Run Tauri application
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::employee::create_employee,
            commands::employee::get_employee_by_id,
            commands::employee::delete_employee,
            commands::employee::list_employees,
            commands::mission::create_mission,
            commands::mission::get_mission_by_id,
            commands::mission::list_missions,
            commands::leave::create_leave,
            commands::leave::get_leave_by_id,
            commands::leave::update_leave_status,
            commands::leave::list_leaves_for_employee,
            commands::vehicle::create_vehicle,
            commands::vehicle::get_vehicle_by_id,
            commands::vehicle::record_odometer,
            commands::vehicle::get_odometer_entry,
            commands::vehicle::list_vehicles,
            commands::note::create_note,
            commands::note::get_note_by_id,
            commands::note::list_notes,
        ])
        .run(tauri::generate_context!())?;

    Ok(())
}

/// Run as standalone binary (non-Tauri mode)
#[cfg(not(feature = "tauri"))]
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let db_path = get_database_path()?;
    let db = database::Database::initialize(&db_path)?;
    *APP_STATE.lock().unwrap() = Some(db);

    println!("ATLAS SHIFT 2.0 initialized");
    println!("Database: {:?}", db_path);
    println!("Available commands: list_employees, get_employee_by_id, create_employee, delete_employee");
    println!("Run with 'tauri' feature for desktop app.");

    Ok(())
}

/// Get the database path for the application
#[cfg(feature = "tauri")]
fn get_database_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let data_dir = tauri::api::path::app_data_dir(&tauri::Config::default())
        .ok_or("Failed to get app data directory")?;
    Ok(data_dir.join("atlas_shift.db"))
}

/// Get the database path for non-Tauri mode
#[cfg(not(feature = "tauri"))]
fn get_database_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    Ok(PathBuf::from("atlas_shift.db"))
}

/// Get the database instance
pub fn get_database() -> Result<std::sync::MutexGuard<'static, Option<Database>>, std::sync::PoisonError<std::sync::Mutex<Option<Database>>>> {
    Ok(APP_STATE.lock().unwrap())
}