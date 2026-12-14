use serde::Serialize;
use tauri::State;

use crate::errors::AppResult;
use crate::integrations;
use crate::services::discovery::{self, ScanReport};
use crate::state::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformStatus {
    pub id: String,
    pub name: String,
    /// false for platforms on the roadmap without an implementation.
    pub supported: bool,
    pub detected: bool,
    pub location: Option<String>,
    pub game_count: i64,
}

#[tauri::command(async)]
pub fn scan_platforms(state: State<'_, AppState>, only: Option<Vec<String>>) -> AppResult<ScanReport> {
    discovery::scan(&state, only.as_deref())
}

#[tauri::command(async)]
pub fn platform_status(state: State<'_, AppState>) -> AppResult<Vec<PlatformStatus>> {
    let conn = state.conn()?;
    let count = |platform: &str| -> i64 {
        conn.query_row("SELECT COUNT(*) FROM games WHERE platform = ?1", [platform], |r| r.get(0))
            .unwrap_or(0)
    };
    let mut out: Vec<PlatformStatus> = integrations::all()
        .iter()
        .map(|i| {
            let location = i.detect();
            PlatformStatus {
                id: i.id().to_string(),
                name: i.name().to_string(),
                supported: true,
                detected: location.is_some(),
                location: location.map(|p| p.to_string_lossy().to_string()),
                game_count: count(i.id()),
            }
        })
        .collect();
    out.push(PlatformStatus {
        id: "standalone".into(),
        name: "Standalone games".into(),
        supported: true,
        detected: true,
        location: None,
        game_count: count("standalone"),
    });
    for (id, name) in integrations::PLANNED {
        out.push(PlatformStatus {
            id: id.to_string(),
            name: name.to_string(),
            supported: false,
            detected: false,
            location: None,
            game_count: 0,
        });
    }
    Ok(out)
}
