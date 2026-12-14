pub mod artwork;
pub mod discovery;
pub mod launcher;
pub mod tracker;

use tauri::{AppHandle, Manager};

use crate::database::repositories as repo;
use crate::state::AppState;

/// Best-effort activity logging from background threads.
pub fn log_activity(app: &AppHandle, kind: &str, level: &str, message: &str) {
    let state = app.state::<AppState>();
    let lock = state.conn();
    if let Ok(conn) = lock {
        let _ = repo::log_activity(&conn, kind, level, message);
    }
}
