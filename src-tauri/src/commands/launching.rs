use tauri::{AppHandle, State};

use crate::database::repositories as repo;
use crate::errors::AppResult;
use crate::services::{launcher, tracker};
use crate::state::AppState;

#[tauri::command(async)]
pub fn launch_game(app: AppHandle, state: State<'_, AppState>, id: i64) -> AppResult<()> {
    let game = {
        let conn = state.conn()?;
        repo::get_game(&conn, id)?
    };
    match launcher::launch(&app, &game) {
        Ok(pid) => {
            {
                let conn = state.conn()?;
                repo::log_activity(&conn, "launch", "info", &format!("Launched {}", game.title))?;
            }
            tracker::start(app.clone(), game, pid);
            Ok(())
        }
        Err(e) => {
            if let Ok(conn) = state.conn() {
                let _ = repo::log_activity(&conn, "launch", "error", &format!("{}: {e}", game.title));
            }
            Err(e)
        }
    }
}

/// Opens the install dialog in the game's own launcher (Steam, Epic).
#[tauri::command(async)]
pub fn install_game(app: AppHandle, state: State<'_, AppState>, id: i64) -> AppResult<()> {
    let game = {
        let conn = state.conn()?;
        repo::get_game(&conn, id)?
    };
    let result = launcher::install(&app, &game);
    let conn = state.conn()?;
    match &result {
        Ok(()) => repo::log_activity(
            &conn,
            "install",
            "info",
            &format!("Opened the install dialog for {}", game.title),
        )?,
        Err(e) => repo::log_activity(&conn, "install", "error", &format!("{}: {e}", game.title))?,
    }
    result
}
