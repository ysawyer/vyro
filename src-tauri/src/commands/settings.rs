use std::collections::HashMap;

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::database::repositories as repo;
use crate::errors::{AppError, AppResult};
use crate::state::AppState;

const ALLOWED_KEYS: &[&str] = &["accent", "view_mode", "card_size", "sort", "sidebar_collapsed"];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub data_dir: String,
}

#[tauri::command(async)]
pub fn get_preferences(state: State<'_, AppState>) -> AppResult<HashMap<String, String>> {
    let conn = state.conn()?;
    repo::all_prefs(&conn)
}

#[tauri::command(async)]
pub fn set_preference(state: State<'_, AppState>, key: String, value: String) -> AppResult<()> {
    if !ALLOWED_KEYS.contains(&key.as_str()) {
        return Err(AppError::msg("Unknown setting"));
    }
    if key == "accent" {
        let ok = value.len() == 7
            && value.starts_with('#')
            && value[1..].chars().all(|c| c.is_ascii_hexdigit());
        if !ok {
            return Err(AppError::msg("Accent must be a #RRGGBB color"));
        }
    }
    let conn = state.conn()?;
    repo::set_pref(&conn, &key, &value)
}

#[tauri::command(async)]
pub fn api_key_status(state: State<'_, AppState>) -> AppResult<bool> {
    let conn = state.conn()?;
    let key = repo::get_pref(&conn, "steamgriddb_key")?;
    Ok(key.map(|k| !k.is_empty()).unwrap_or(false))
}

#[tauri::command(async)]
pub fn app_info(app: AppHandle, state: State<'_, AppState>) -> AppResult<AppInfo> {
    Ok(AppInfo {
        version: app.package_info().version.to_string(),
        data_dir: state.data_dir.to_string_lossy().to_string(),
    })
}

#[tauri::command(async)]
pub fn open_data_dir(app: AppHandle, state: State<'_, AppState>) -> AppResult<()> {
    app.opener()
        .open_path(state.data_dir.to_string_lossy().to_string(), None::<&str>)
        .map_err(|e| AppError::msg(format!("Could not open the data folder: {e}")))
}

/// Opens a SteamGridDB page in the default browser. Nothing else may be opened.
#[tauri::command(async)]
pub fn open_external(app: AppHandle, url: String) -> AppResult<()> {
    if !url.starts_with("https://www.steamgriddb.com/") {
        return Err(AppError::msg("That link is not allowed"));
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| AppError::msg(format!("Could not open the browser: {e}")))
}

/// Writes a consistent copy of the database into `backups/` and returns its path.
#[tauri::command(async)]
pub fn backup_database(state: State<'_, AppState>) -> AppResult<String> {
    let name = format!("vyro-{}.db", chrono::Utc::now().format("%Y%m%d-%H%M%S"));
    let path = state.data_dir.join("backups").join(name);
    let path_str = path.to_string_lossy().to_string();
    let conn = state.conn()?;
    conn.execute("VACUUM INTO ?1", [&path_str])?;
    repo::log_activity(&conn, "backup", "info", &format!("Database backed up to {path_str}"))?;
    Ok(path_str)
}

/// Deletes downloaded covers (except locked ones) and clears their references.
#[tauri::command(async)]
pub fn clear_artwork_cache(state: State<'_, AppState>) -> AppResult<usize> {
    let conn = state.conn()?;
    let games = repo::list_games(&conn)?;
    let mut removed = 0;
    for g in games.iter().filter(|g| !g.cover_locked) {
        if let Some(path) = &g.cover_path {
            let p = std::path::Path::new(path);
            // Only ever delete inside VYRO's own artwork folder.
            if p.starts_with(state.artwork_dir()) {
                let _ = std::fs::remove_file(p);
            }
            conn.execute(
                "UPDATE games SET cover_path = NULL, metadata_source = NULL WHERE id = ?1",
                [g.id],
            )?;
            removed += 1;
        }
    }
    repo::log_activity(&conn, "artwork", "info", &format!("Cleared {removed} cached covers"))?;
    Ok(removed)
}
