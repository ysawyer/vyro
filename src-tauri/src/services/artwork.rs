use std::time::Duration;

use serde_json::Value;

use crate::database::repositories as repo;
use crate::errors::{AppError, AppResult};
use crate::models::Game;
use crate::state::AppState;
use crate::utils::normalize_title;

const BASE: &str = "https://www.steamgriddb.com/api/v2";
const MAX_IMAGE_BYTES: usize = 15 * 1024 * 1024;

fn client() -> AppResult<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("VYRO/0.1")
        .build()?)
}

async fn get_json(client: &reqwest::Client, key: &str, url: &str) -> AppResult<Value> {
    let resp = client.get(url).bearer_auth(key).send().await?;
    let status = resp.status();
    if status == reqwest::StatusCode::UNAUTHORIZED {
        return Err(AppError::msg("SteamGridDB rejected the API key. Check it in Settings."));
    }
    if !status.is_success() {
        return Err(AppError::msg(format!("SteamGridDB returned HTTP {status}")));
    }
    Ok(resp.json::<Value>().await?)
}

/// Finds a cover image URL for the game, or explains why none was found.
async fn find_cover_url(client: &reqwest::Client, key: &str, game: &Game) -> AppResult<String> {
    let steam_id = game
        .platform_id
        .as_deref()
        .filter(|p| game.platform == "steam" && !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()));

    let grids = if let Some(appid) = steam_id {
        get_json(client, key, &format!("{BASE}/grids/steam/{appid}?dimensions=600x900&types=static")).await?
    } else {
        let mut url = reqwest::Url::parse(BASE).map_err(|e| AppError::msg(e.to_string()))?;
        url.path_segments_mut()
            .map_err(|_| AppError::msg("invalid SteamGridDB URL"))?
            .extend(["search", "autocomplete", game.title.as_str()]);
        let found = get_json(client, key, url.as_str()).await?;
        let wanted = normalize_title(&game.title);
        let sgdb_id = found["data"]
            .as_array()
            .and_then(|list| {
                list.iter()
                    .find(|g| g["name"].as_str().map(normalize_title).as_deref() == Some(wanted.as_str()))
            })
            .and_then(|g| g["id"].as_i64())
            .ok_or_else(|| {
                AppError::msg(format!(
                    "No confident SteamGridDB match for \"{}\". Edit the game title and try again.",
                    game.title
                ))
            })?;
        get_json(client, key, &format!("{BASE}/grids/game/{sgdb_id}?dimensions=600x900&types=static")).await?
    };

    grids["data"][0]["url"]
        .as_str()
        .filter(|u| u.starts_with("https://"))
        .map(str::to_string)
        .ok_or_else(|| AppError::msg(format!("SteamGridDB has no cover for \"{}\"", game.title)))
}

pub async fn fetch_for_game(state: &AppState, game_id: i64) -> AppResult<Game> {
    let (game, key) = {
        let conn = state.conn()?;
        (repo::get_game(&conn, game_id)?, repo::get_pref(&conn, "steamgriddb_key")?)
    };
    if game.cover_locked {
        return Err(AppError::msg("Artwork is locked for this game"));
    }
    let key = key
        .filter(|k| !k.trim().is_empty())
        .ok_or_else(|| AppError::msg("Add your SteamGridDB API key in Settings first"))?;

    let client = client()?;
    let url = find_cover_url(&client, &key, &game).await?;

    let bytes = client.get(&url).send().await?.error_for_status()?.bytes().await?;
    if bytes.is_empty() || bytes.len() > MAX_IMAGE_BYTES {
        return Err(AppError::msg("The downloaded image was empty or too large"));
    }
    let ext = url
        .rsplit('.')
        .next()
        .map(|e| e.to_lowercase())
        .filter(|e| ["png", "jpg", "jpeg", "webp"].contains(&e.as_str()))
        .unwrap_or_else(|| "png".to_string());

    let dir = state.artwork_dir();
    let final_path = dir.join(format!("{game_id}.{ext}"));
    let tmp_path = dir.join(format!("{game_id}.tmp"));
    std::fs::write(&tmp_path, &bytes)?;
    std::fs::rename(&tmp_path, &final_path)?;

    let conn = state.conn()?;
    repo::set_cover(&conn, game_id, &final_path.to_string_lossy(), "steamgriddb")?;
    repo::get_game(&conn, game_id)
}

/// Checks a SteamGridDB API key with one lightweight request.
pub async fn validate_key(key: &str) -> AppResult<()> {
    let client = client()?;
    let resp = client
        .get(format!("{BASE}/search/autocomplete/portal"))
        .bearer_auth(key)
        .send()
        .await
        .map_err(|_| AppError::msg("Could not reach SteamGridDB. Check your internet connection and try again."))?;
    let status = resp.status();
    if status.is_success() {
        Ok(())
    } else if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
        Err(AppError::msg("SteamGridDB rejected that key. Copy it again from your API preferences."))
    } else {
        Err(AppError::msg(format!("SteamGridDB returned HTTP {status}")))
    }
}
