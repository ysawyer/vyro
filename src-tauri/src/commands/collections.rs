use tauri::State;

use crate::database::repositories as repo;
use crate::errors::AppResult;
use crate::models::Collection;
use crate::state::AppState;

#[tauri::command(async)]
pub fn list_collections(state: State<'_, AppState>) -> AppResult<Vec<Collection>> {
    let conn = state.conn()?;
    repo::list_collections(&conn)
}

#[tauri::command(async)]
pub fn create_collection(state: State<'_, AppState>, name: String) -> AppResult<()> {
    let conn = state.conn()?;
    repo::create_collection(&conn, &name)
}

#[tauri::command(async)]
pub fn delete_collection(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    let conn = state.conn()?;
    repo::delete_collection(&conn, id)
}

#[tauri::command(async)]
pub fn add_to_collection(state: State<'_, AppState>, collection_id: i64, game_id: i64) -> AppResult<()> {
    let conn = state.conn()?;
    repo::add_to_collection(&conn, collection_id, game_id)
}

#[tauri::command(async)]
pub fn remove_from_collection(state: State<'_, AppState>, collection_id: i64, game_id: i64) -> AppResult<()> {
    let conn = state.conn()?;
    repo::remove_from_collection(&conn, collection_id, game_id)
}

#[tauri::command(async)]
pub fn collection_game_ids(state: State<'_, AppState>, collection_id: i64) -> AppResult<Vec<i64>> {
    let conn = state.conn()?;
    repo::collection_game_ids(&conn, collection_id)
}

#[tauri::command(async)]
pub fn collections_for_game(state: State<'_, AppState>, game_id: i64) -> AppResult<Vec<i64>> {
    let conn = state.conn()?;
    repo::collections_for_game(&conn, game_id)
}
