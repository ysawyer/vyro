use std::path::{Path, PathBuf};

use super::{DiscoveredGame, Integration};
use crate::windows_reg;

pub struct Gog;

const GAMES_KEY: &str = r"SOFTWARE\WOW6432Node\GOG.com\Games";

impl Integration for Gog {
    fn id(&self) -> &'static str {
        "gog"
    }
    fn name(&self) -> &'static str {
        "GOG"
    }
    fn detect(&self) -> Option<PathBuf> {
        windows_reg::hklm_string(r"SOFTWARE\WOW6432Node\GOG.com\GalaxyClient\paths", "client")
            .map(PathBuf::from)
            .filter(|p| p.exists())
            .or_else(|| (!windows_reg::hklm_subkeys(GAMES_KEY).is_empty()).then(|| PathBuf::from(GAMES_KEY)))
    }

    fn discover(&self) -> Result<Vec<DiscoveredGame>, String> {
        let mut out = Vec::new();
        for id in windows_reg::hklm_subkeys(GAMES_KEY) {
            let key = format!(r"{GAMES_KEY}\{id}");
            let get = |name: &str| windows_reg::hklm_string(&key, name);
            let (Some(title), Some(dir)) = (get("gameName"), get("path")) else {
                continue;
            };
            let exe = get("exe")
                .map(|e| {
                    let p = PathBuf::from(&e);
                    if p.is_absolute() { p } else { Path::new(&dir).join(e) }
                })
                .filter(|p| p.is_file());
            let Some(exe) = exe else { continue };
            out.push(DiscoveredGame {
                platform: "gog",
                platform_id: id,
                title,
                install_dir: Some(dir.clone()),
                exe_path: Some(exe.to_string_lossy().to_string()),
                launch_kind: "exe",
                launch_target: exe.to_string_lossy().to_string(),
                working_dir: Some(dir),
                installed: true,
            });
        }
        Ok(out)
    }
}
