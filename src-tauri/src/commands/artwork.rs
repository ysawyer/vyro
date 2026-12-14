use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::database::repositories as repo;
use crate::errors::{AppError, AppResult};
use crate::models::Game;
use crate::services::artwork;
use crate::state::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtworkSummary {
    pub updated: usize,
    pub failed: usize,
    pub first_error: Option<String>,
}

#[derive(Clone, Serialize)]
struct Progress {
    done: usize,
    total: usize,
}

#[tauri::command]
pub async fn fetch_artwork(state: State<'_, AppState>, game_id: i64) -> AppResult<Game> {
    artwork::fetch_for_game(&state, game_id).await
}

/// Downloads covers for every game that has none. Sequential, so providers are never flooded.
#[tauri::command]
pub async fn fetch_missing_artwork(app: AppHandle, state: State<'_, AppState>) -> AppResult<ArtworkSummary> {
    let ids: Vec<i64> = {
        let conn = state.conn()?;
        repo::list_games(&conn)?
            .into_iter()
            .filter(|g| g.cover_path.is_none() && !g.cover_locked)
            .map(|g| g.id)
            .collect()
    };
    let total = ids.len();
    let mut summary = ArtworkSummary { updated: 0, failed: 0, first_error: None };
    for (i, id) in ids.into_iter().enumerate() {
        match artwork::fetch_for_game(&state, id).await {
            Ok(_) => summary.updated += 1,
            Err(e) => {
                summary.failed += 1;
                let msg = e.to_string();
                // A bad or missing key will fail every request; stop instead of retrying.
                let fatal = msg.contains("API key");
                if summary.first_error.is_none() {
                    summary.first_error = Some(msg);
                }
                if fatal {
                    break;
                }
            }
        }
        let _ = app.emit("artwork-progress", Progress { done: i + 1, total });
    }
    let conn = state.conn()?;
    repo::log_activity(
        &conn,
        "artwork",
        if summary.failed > 0 { "warn" } else { "info" },
        &format!("Artwork: {} downloaded, {} without a result", summary.updated, summary.failed),
    )?;
    Ok(summary)
}

/// Verifies the key with SteamGridDB and stores it only when it works.
#[tauri::command]
pub async fn save_api_key(state: State<'_, AppState>, key: String) -> AppResult<()> {
    let key = key.trim().to_string();
    if key.is_empty() {
        return Err(AppError::msg("Paste your SteamGridDB API key first"));
    }
    artwork::validate_key(&key).await?;
    let conn = state.conn()?;
    repo::set_pref(&conn, "steamgriddb_key", &key)?;
    repo::log_activity(&conn, "artwork", "info", "SteamGridDB API key saved")?;
    Ok(())
}
