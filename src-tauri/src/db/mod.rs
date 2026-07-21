// src-tauri/src/db/mod.rs
use directories::ProjectDirs;
use rusqlite::{Connection, Result};
use std::fs;
use std::path::PathBuf;

pub fn get_db_path() -> PathBuf {
    // Maps to ~/.local/share/solanium/ on Linux
    let proj_dirs =
        ProjectDirs::from("com", "solanium", "app").expect("Could not determine home directory");

    let data_dir = proj_dirs.data_dir();

    if !data_dir.exists() {
        fs::create_dir_all(data_dir).expect("Failed to create data directory");
    }

    data_dir.join("solanium.sqlite")
}

pub fn init() -> rusqlite::Result<rusqlite::Connection> {
    // Keep whatever your get_db_path() logic is here!
    let conn = rusqlite::Connection::open(get_db_path())?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS sessions (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            tag TEXT NOT NULL,
            status TEXT NOT NULL,
            created_at INTEGER NOT NULL,
            completed_at INTEGER,
            work_duration INTEGER DEFAULT 1500
        )",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS session_intervals (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            session_id TEXT NOT NULL,
            start_time INTEGER NOT NULL,
            end_time INTEGER,
            interval_type TEXT DEFAULT 'focus',
            FOREIGN KEY(session_id) REFERENCES sessions(id)
        )",
        [],
    )?;

    // The permanent migration just in case the table already existed
    let _ = conn.execute(
        "ALTER TABLE session_intervals ADD COLUMN interval_type TEXT DEFAULT 'focus'",
        [],
    );
    let _ = conn.execute(
        "ALTER TABLE sessions ADD COLUMN focus_extension INTEGER DEFAULT 0",
        [],
    );

    let _ = conn.execute(
        "ALTER TABLE sessions ADD COLUMN break_extension INTEGER DEFAULT 0",
        [],
    );

    // Per-session focus duration (seconds). Older rows default to the classic 25 min.
    let _ = conn.execute(
        "ALTER TABLE sessions ADD COLUMN work_duration INTEGER DEFAULT 1500",
        [],
    );

    Ok(conn)
}
