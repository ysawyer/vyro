use tauri::State;

use crate::database::repositories as repo;
use crate::errors::AppResult;
use crate::models::*;
use crate::state::AppState;

#[tauri::command(async)]
pub fn list_games(state: State<'_, AppState>) -> AppResult<Vec<Game>> {
    let conn = state.conn()?;
    repo::list_games(&conn)
}

#[tauri::command(async)]
pub fn add_standalone(state: State<'_, AppState>, input: NewStandalone) -> AppResult<Game> {
    let conn = state.conn()?;
    let game = repo::insert_standalone(&conn, &input)?;
    repo::log_activity(&conn, "library", "info", &format!("Added {}", game.title))?;
    Ok(game)
}

#[tauri::command(async)]
pub fn update_game(state: State<'_, AppState>, id: i64, patch: GamePatch) -> AppResult<Game> {
    let conn = state.conn()?;
    repo::update_game(&conn, id, patch)
}

#[tauri::command(async)]
pub fn set_game_flag(state: State<'_, AppState>, id: i64, flag: String, value: bool) -> AppResult<Game> {
    let conn = state.conn()?;
    repo::set_flag(&conn, id, &flag, value)
}

#[tauri::command(async)]
pub fn set_rating(state: State<'_, AppState>, id: i64, rating: Option<i64>) -> AppResult<Game> {
    let conn = state.conn()?;
    repo::set_rating(&conn, id, rating)
}

/// Removes the entry from VYRO only. Game files and saves are never touched.
#[tauri::command(async)]
pub fn remove_game(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    let conn = state.conn()?;
    let game = repo::get_game(&conn, id)?;
    repo::remove_game(&conn, id)?;
    repo::log_activity(&conn, "library", "info", &format!("Removed {} from VYRO", game.title))?;
    Ok(())
}

#[tauri::command(async)]
pub fn list_sessions(state: State<'_, AppState>, game_id: i64) -> AppResult<Vec<PlaySession>> {
    let conn = state.conn()?;
    repo::list_sessions(&conn, game_id)
}

#[tauri::command(async)]
pub fn list_activity(state: State<'_, AppState>) -> AppResult<Vec<ActivityEntry>> {
    let conn = state.conn()?;
    repo::list_activity(&conn)
}
