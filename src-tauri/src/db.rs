use rusqlite::{Connection, params};
use std::path::Path;
use std::sync::Mutex;
use tauri::AppHandle;
use tauri::Manager;

pub struct DbState {
    pub conn: Mutex<Option<Connection>>,
    pub db_path: Mutex<Option<std::path::PathBuf>>,
}

pub fn init_db(app: &AppHandle, db_path: &Path) -> Result<(), String> {
    let conn = Connection::open(db_path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA busy_timeout = 5000;",
    )
    .map_err(|e| e.to_string())?;
    // run migrations
    let sql = include_str!("../migrations/0001_initial.sql");
    conn.execute_batch(sql).map_err(|e| e.to_string())?;
    // ensure default workspace
    let now = chrono::Utc::now().to_rfc3339();
    conn.execute(
        "INSERT OR IGNORE INTO workspaces (id, name, created_at, updated_at) VALUES (?1, ?2, ?3, ?4)",
        params!["default", "Workspace Principal", now, now],
    )
    .map_err(|e| e.to_string())?;
    // schema metadata
    conn.execute(
        "INSERT OR REPLACE INTO schema_metadata (key, value) VALUES ('schema_version', '1')",
        [],
    )
    .map_err(|e| e.to_string())?;
    let state = app.state::<DbState>();
    *state.conn.lock().unwrap() = Some(conn);
    *state.db_path.lock().unwrap() = Some(db_path.to_path_buf());
    Ok(())
}

pub fn with_conn<F, T>(state: &DbState, f: F) -> Result<T, String>
where
    F: FnOnce(&Connection) -> Result<T, String>,
{
    let guard = state.conn.lock().map_err(|e| e.to_string())?;
    let conn = guard
        .as_ref()
        .ok_or_else(|| "db not initialized".to_string())?;
    f(conn)
}

pub fn with_conn_mut<F, T>(state: &DbState, f: F) -> Result<T, String>
where
    F: FnOnce(&mut Connection) -> Result<T, String>,
{
    let mut guard = state.conn.lock().map_err(|e| e.to_string())?;
    let conn = guard
        .as_mut()
        .ok_or_else(|| "db not initialized".to_string())?;
    f(conn)
}
