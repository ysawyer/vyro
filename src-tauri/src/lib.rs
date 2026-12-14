mod commands;
mod database;
mod errors;
mod integrations;
mod models;
mod services;
mod state;
mod utils;
mod windows_reg;

use tauri::Manager;

use crate::commands::*;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // %APPDATA%\VYRO on Windows.
            let dir = app.path().data_dir()?.join("VYRO");
            let state = state::AppState::init(dir)?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            games::list_games,
            games::add_standalone,
            games::update_game,
            games::set_game_flag,
            games::set_rating,
            games::remove_game,
            games::list_sessions,
            games::list_activity,
            collections::list_collections,
            collections::create_collection,
            collections::delete_collection,
            collections::add_to_collection,
            collections::remove_from_collection,
            collections::collection_game_ids,
            collections::collections_for_game,
            scanning::scan_platforms,
            scanning::platform_status,
            launching::launch_game,
            launching::install_game,
            artwork::fetch_artwork,
            artwork::fetch_missing_artwork,
            artwork::save_api_key,
            settings::get_preferences,
            settings::set_preference,
            settings::api_key_status,
            settings::app_info,
            settings::open_data_dir,
            settings::open_external,
            settings::backup_database,
            settings::clear_artwork_cache,
        ])
        .run(tauri::generate_context!())
        .expect("error while running VYRO");
}
