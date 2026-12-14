use rusqlite::Row;
use serde::{Deserialize, Serialize};

pub const GAME_COLS: &str = "id,title,platform,platform_id,description,developer,publisher,release_date,genres,install_dir,exe_path,launch_kind,launch_target,launch_args,working_dir,env_vars,installed,favorite,hidden,playtime_seconds,last_played,date_added,rating,notes,cover_path,cover_locked,metadata_source";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: i64,
    pub title: String,
    pub platform: String,
    pub platform_id: Option<String>,
    pub description: Option<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub release_date: Option<String>,
    pub genres: Option<String>,
    pub install_dir: Option<String>,
    pub exe_path: Option<String>,
    pub launch_kind: String,
    pub launch_target: String,
    pub launch_args: String,
    pub working_dir: Option<String>,
    pub env_vars: String,
    pub installed: bool,
    pub favorite: bool,
    pub hidden: bool,
    pub playtime_seconds: i64,
    pub last_played: Option<String>,
    pub date_added: String,
    pub rating: Option<i64>,
    pub notes: Option<String>,
    pub cover_path: Option<String>,
    pub cover_locked: bool,
    pub metadata_source: Option<String>,
}

impl Game {
    pub fn from_row(r: &Row<'_>) -> rusqlite::Result<Game> {
        Ok(Game {
            id: r.get("id")?,
            title: r.get("title")?,
            platform: r.get("platform")?,
            platform_id: r.get("platform_id")?,
            description: r.get("description")?,
            developer: r.get("developer")?,
            publisher: r.get("publisher")?,
            release_date: r.get("release_date")?,
            genres: r.get("genres")?,
            install_dir: r.get("install_dir")?,
            exe_path: r.get("exe_path")?,
            launch_kind: r.get("launch_kind")?,
            launch_target: r.get("launch_target")?,
            launch_args: r.get("launch_args")?,
            working_dir: r.get("working_dir")?,
            env_vars: r.get("env_vars")?,
            installed: r.get("installed")?,
            favorite: r.get("favorite")?,
            hidden: r.get("hidden")?,
            playtime_seconds: r.get("playtime_seconds")?,
            last_played: r.get("last_played")?,
            date_added: r.get("date_added")?,
            rating: r.get("rating")?,
            notes: r.get("notes")?,
            cover_path: r.get("cover_path")?,
            cover_locked: r.get("cover_locked")?,
            metadata_source: r.get("metadata_source")?,
        })
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GamePatch {
    pub title: Option<String>,
    pub description: Option<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub release_date: Option<String>,
    pub genres: Option<String>,
    pub notes: Option<String>,
    pub launch_args: Option<String>,
    pub working_dir: Option<String>,
    pub env_vars: Option<String>,
    pub launch_target: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewStandalone {
    pub title: Option<String>,
    pub exe_path: String,
    pub args: Option<String>,
    pub working_dir: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Collection {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
    pub game_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaySession {
    pub id: i64,
    pub game_id: i64,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub duration_seconds: i64,
    pub is_open: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEntry {
    pub id: i64,
    pub ts: String,
    pub kind: String,
    pub level: String,
    pub message: String,
}
