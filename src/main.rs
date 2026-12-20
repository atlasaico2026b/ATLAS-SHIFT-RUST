//! ATLAS SHIFT 2.0 - Main Entry Point (Tauri Desktop Application)
//!
//! Persian (RTL) offline-first HR operations application for shift workers.

#![cfg_attr(
  not(debug_assertions),
  windows_subsystem = "windows"
)]

use std::process;

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .init();

    // Run the Tauri application
    match atlas_shift_core::run() {
        Ok(()) => {},
        Err(e) => {
            eprintln!("Failed to start application: {}", e);
            log::error!("Application startup error: {}", e);
            process::exit(1);
        }
    }
}