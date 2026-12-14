use std::path::{Path, PathBuf};
use std::process::Command;

use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

use crate::errors::{AppError, AppResult};
use crate::models::Game;
use crate::utils::split_args;

/// Launcher URI schemes VYRO is willing to open. Anything else is refused.
const ALLOWED_URI_PREFIXES: &[&str] = &["steam://", "com.epicgames.launcher://"];

fn open_uri(app: &AppHandle, uri: &str) -> AppResult<()> {
    if !ALLOWED_URI_PREFIXES.iter().any(|p| uri.starts_with(p)) {
        return Err(AppError::msg("This game has a launch link VYRO does not trust"));
    }
    app.opener()
        .open_url(uri.to_string(), None::<&str>)
        .map_err(|e| AppError::msg(format!("Could not open the game launcher: {e}")))
}

/// Builds the launcher link that opens the install dialog for a game.
pub fn install_uri_for(platform: &str, platform_id: Option<&str>, launch_target: &str) -> Option<String> {
    match platform {
        "steam" => platform_id
            .filter(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
            .map(|id| format!("steam://install/{id}")),
        "epic" => launch_target.contains("action=launch").then(|| {
            launch_target
                .replace("action=launch&silent=true", "action=install")
                .replace("action=launch", "action=install")
        }),
        _ => None,
    }
}

/// Opens the original launcher's install dialog. The launcher does the download.
pub fn install(app: &AppHandle, game: &Game) -> AppResult<()> {
    if game.installed {
        return Err(AppError::msg(format!("{} is already installed", game.title)));
    }
    let uri = install_uri_for(&game.platform, game.platform_id.as_deref(), &game.launch_target)
        .ok_or_else(|| {
            AppError::msg(format!(
                "VYRO cannot start installs for {} games yet. Install it from its launcher, then scan again.",
                game.platform
            ))
        })?;
    open_uri(app, &uri)
}

/// Starts the game. Returns the spawned process id for direct executable launches.
pub fn launch(app: &AppHandle, game: &Game) -> AppResult<Option<u32>> {
    if !game.installed {
        return Err(AppError::msg(format!(
            "{} is not installed. Use Install to open its launcher.",
            game.title
        )));
    }
    match game.launch_kind.as_str() {
        "uri" => {
            open_uri(app, &game.launch_target)?;
            Ok(None)
        }
        "exe" => {
            let exe = Path::new(&game.launch_target);
            if !exe.is_file() {
                return Err(AppError::msg(format!(
                    "The executable no longer exists: {}",
                    game.launch_target
                )));
            }
            let ext = exe
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if !["exe", "bat", "cmd", "com"].contains(&ext.as_str()) {
                return Err(AppError::msg("Only .exe, .bat and .cmd files can be launched"));
            }
            let mut cmd = Command::new(exe);
            cmd.args(split_args(&game.launch_args));
            let workdir: Option<PathBuf> = game
                .working_dir
                .as_deref()
                .filter(|w| !w.trim().is_empty())
                .map(PathBuf::from)
                .or_else(|| exe.parent().map(Path::to_path_buf));
            if let Some(dir) = workdir {
                cmd.current_dir(dir);
            }
            for line in game.env_vars.lines() {
                if let Some((k, v)) = line.split_once('=') {
                    let k = k.trim();
                    if !k.is_empty() {
                        cmd.env(k, v.trim());
                    }
                }
            }
            let child = cmd
                .spawn()
                .map_err(|e| AppError::msg(format!("Could not start {}: {e}", game.title)))?;
            Ok(Some(child.id()))
        }
        other => Err(AppError::msg(format!("Unknown launch type: {other}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_steam_install_link() {
        assert_eq!(
            install_uri_for("steam", Some("1245620"), "steam://rungameid/1245620").as_deref(),
            Some("steam://install/1245620")
        );
        assert!(install_uri_for("steam", Some("12; calc"), "x").is_none());
    }

    #[test]
    fn builds_epic_install_link() {
        let launch = "com.epicgames.launcher://apps/ns%3Aitem%3AApp?action=launch&silent=true";
        assert_eq!(
            install_uri_for("epic", Some("App"), launch).as_deref(),
            Some("com.epicgames.launcher://apps/ns%3Aitem%3AApp?action=install")
        );
    }

    #[test]
    fn unsupported_platforms_have_no_install_link() {
        assert!(install_uri_for("gog", Some("1"), "C:\\x.exe").is_none());
    }
}
