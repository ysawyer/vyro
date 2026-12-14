use std::collections::HashSet;

use serde::Serialize;

use crate::database::repositories as repo;
use crate::errors::AppResult;
use crate::integrations;
use crate::state::AppState;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformScan {
    pub id: String,
    pub name: String,
    pub detected: bool,
    pub found: usize,
    pub added: usize,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub platforms: Vec<PlatformScan>,
    pub added: usize,
}

/// Scans the selected platforms (all when `only` is None). Discovery runs without
/// holding the database lock; results are written in one transaction per platform.
pub fn scan(state: &AppState, only: Option<&[String]>) -> AppResult<ScanReport> {
    let mut platforms = Vec::new();
    let mut added_total = 0;

    for integ in integrations::all() {
        if let Some(list) = only {
            if !list.iter().any(|p| p == integ.id()) {
                continue;
            }
        }
        let mut entry = PlatformScan {
            id: integ.id().to_string(),
            name: integ.name().to_string(),
            detected: false,
            found: 0,
            added: 0,
            error: None,
        };

        if integ.detect().is_none() {
            platforms.push(entry);
            continue;
        }
        entry.detected = true;

        match integ.discover() {
            Ok(list) => {
                let mut conn = state.conn()?;
                let tx = conn.transaction()?;
                let mut seen = HashSet::new();
                for game in &list {
                    if repo::upsert_discovered(&tx, game)? {
                        entry.added += 1;
                    }
                    seen.insert(game.platform_id.clone());
                }
                repo::mark_missing(&tx, integ.id(), &seen)?;
                tx.commit()?;
                entry.found = list.len();
                added_total += entry.added;
                let _ = repo::log_activity(
                    &conn,
                    "scan",
                    "info",
                    &format!("{}: found {} games, {} new", entry.name, entry.found, entry.added),
                );
            }
            Err(e) => {
                if let Ok(conn) = state.conn() {
                    let _ = repo::log_activity(&conn, "scan", "error", &format!("{}: {e}", entry.name));
                }
                entry.error = Some(e);
            }
        }
        platforms.push(entry);
    }

    Ok(ScanReport { platforms, added: added_total })
}
