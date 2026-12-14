use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{DiscoveredGame, Integration};

pub struct Epic;

fn manifests_dir() -> PathBuf {
    let base = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".to_string());
    PathBuf::from(base)
        .join("Epic")
        .join("EpicGamesLauncher")
        .join("Data")
        .join("Manifests")
}

impl Integration for Epic {
    fn id(&self) -> &'static str {
        "epic"
    }
    fn name(&self) -> &'static str {
        "Epic Games"
    }
    fn detect(&self) -> Option<PathBuf> {
        let dir = manifests_dir();
        dir.is_dir().then_some(dir)
    }

    fn discover(&self) -> Result<Vec<DiscoveredGame>, String> {
        let dir = manifests_dir();
        let entries = std::fs::read_dir(&dir).map_err(|e| format!("cannot read Epic manifests: {e}"))?;
        let mut games = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map(|e| e != "item").unwrap_or(true) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            if let Some(mut g) = parse_manifest(&text) {
                if let Some(dir) = &g.install_dir {
                    g.installed = Path::new(dir).exists();
                }
                games.push(g);
            }
        }
        Ok(games)
    }
}

/// Parses an Epic `.item` manifest. Returns None for DLC, tools and malformed files.
pub fn parse_manifest(json: &str) -> Option<DiscoveredGame> {
    let v: Value = serde_json::from_str(json).ok()?;
    let app_name = v.get("AppName")?.as_str()?.to_string();
    let title = v.get("DisplayName")?.as_str()?.to_string();
    let namespace = v.get("CatalogNamespace")?.as_str()?;
    let item = v.get("CatalogItemId")?.as_str()?;
    if let Some(main) = v.get("MainGameAppName").and_then(Value::as_str) {
        if !main.is_empty() && main != app_name {
            return None; // add-on content
        }
    }
    if let Some(cats) = v.get("AppCategories").and_then(Value::as_array) {
        if !cats.iter().any(|c| c.as_str() == Some("games")) {
            return None;
        }
    }
    let install = v
        .get("InstallLocation")
        .and_then(Value::as_str)
        .map(str::to_string);
    let launch_uri =
        format!("com.epicgames.launcher://apps/{namespace}%3A{item}%3A{app_name}?action=launch&silent=true");
    Some(DiscoveredGame {
        platform: "epic",
        platform_id: app_name,
        title,
        install_dir: install,
        exe_path: None,
        launch_kind: "uri",
        launch_target: launch_uri,
        working_dir: None,
        installed: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_game_manifest() {
        let json = r#"{"AppName":"Sugar","DisplayName":"Rocket League","CatalogNamespace":"9773","CatalogItemId":"abc123",
            "InstallLocation":"C:\\Games\\rocketleague","AppCategories":["public","games","applications"]}"#;
        let g = parse_manifest(json).unwrap();
        assert_eq!(g.title, "Rocket League");
        assert_eq!(g.platform_id, "Sugar");
        assert_eq!(
            g.launch_target,
            "com.epicgames.launcher://apps/9773%3Aabc123%3ASugar?action=launch&silent=true"
        );
    }

    #[test]
    fn skips_dlc_and_non_games() {
        let dlc = r#"{"AppName":"DLC1","MainGameAppName":"Sugar","DisplayName":"Pack","CatalogNamespace":"n","CatalogItemId":"i"}"#;
        assert!(parse_manifest(dlc).is_none());
        let tool = r#"{"AppName":"T","DisplayName":"Tool","CatalogNamespace":"n","CatalogItemId":"i","AppCategories":["public","applications"]}"#;
        assert!(parse_manifest(tool).is_none());
        assert!(parse_manifest("not json").is_none());
    }
}
