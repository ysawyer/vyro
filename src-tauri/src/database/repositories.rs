use std::collections::{HashMap, HashSet};
use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension};

use crate::errors::{AppError, AppResult};
use crate::integrations::DiscoveredGame;
use crate::models::*;
use crate::utils::now_rfc3339;

// ---------- games ----------

pub fn list_games(conn: &Connection) -> AppResult<Vec<Game>> {
    let sql = format!("SELECT {GAME_COLS} FROM games ORDER BY title COLLATE NOCASE");
    let mut st = conn.prepare(&sql)?;
    let rows = st.query_map([], Game::from_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn get_game(conn: &Connection, id: i64) -> AppResult<Game> {
    let sql = format!("SELECT {GAME_COLS} FROM games WHERE id = ?1");
    conn.query_row(&sql, [id], Game::from_row)
        .optional()?
        .ok_or_else(|| AppError::msg("That game is no longer in your library"))
}

/// Inserts or refreshes a discovered game. Returns true when a new row was created.
/// User edits (title, arguments, notes, artwork...) are never overwritten.
pub fn upsert_discovered(conn: &Connection, d: &DiscoveredGame) -> AppResult<bool> {
    let existing: Option<i64> = conn
        .query_row(
            "SELECT id FROM games WHERE platform = ?1 AND platform_id = ?2",
            params![d.platform, d.platform_id],
            |r| r.get(0),
        )
        .optional()?;
    match existing {
        Some(id) => {
            conn.execute(
                "UPDATE games SET installed = ?1, install_dir = ?2, exe_path = ?3,
                        launch_kind = ?4, launch_target = ?5 WHERE id = ?6",
                params![
                    d.installed,
                    d.install_dir,
                    d.exe_path,
                    d.launch_kind,
                    d.launch_target,
                    id
                ],
            )?;
            Ok(false)
        }
        None => {
            conn.execute(
                "INSERT INTO games (title, platform, platform_id, install_dir, exe_path,
                        launch_kind, launch_target, working_dir, installed, date_added)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    d.title,
                    d.platform,
                    d.platform_id,
                    d.install_dir,
                    d.exe_path,
                    d.launch_kind,
                    d.launch_target,
                    d.working_dir,
                    d.installed,
                    now_rfc3339()
                ],
            )?;
            Ok(true)
        }
    }
}

/// Marks games of `platform` that were not seen in the latest scan as not installed.
pub fn mark_missing(conn: &Connection, platform: &str, seen: &HashSet<String>) -> AppResult<usize> {
    let mut st =
        conn.prepare("SELECT id, platform_id FROM games WHERE platform = ?1 AND installed = 1")?;
    let rows = st.query_map([platform], |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?))
    })?;
    let mut stale = Vec::new();
    for row in rows {
        let (id, pid) = row?;
        if !pid.map(|p| seen.contains(&p)).unwrap_or(false) {
            stale.push(id);
        }
    }
    drop(st);
    for id in &stale {
        conn.execute("UPDATE games SET installed = 0 WHERE id = ?1", [id])?;
    }
    Ok(stale.len())
}

pub fn insert_standalone(conn: &Connection, input: &NewStandalone) -> AppResult<Game> {
    let path = Path::new(&input.exe_path);
    if !path.is_file() {
        return Err(AppError::msg("That file does not exist"));
    }
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if !["exe", "bat", "cmd", "com"].contains(&ext.as_str()) {
        return Err(AppError::msg("Choose an .exe, .bat or .cmd file"));
    }
    let platform_id = input.exe_path.to_lowercase().replace('/', "\\");
    let dup: Option<i64> = conn
        .query_row(
            "SELECT id FROM games WHERE platform = 'standalone' AND platform_id = ?1",
            [&platform_id],
            |r| r.get(0),
        )
        .optional()?;
    if dup.is_some() {
        return Err(AppError::msg("That executable is already in your library"));
    }
    let title = input
        .title
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .or_else(|| path.file_stem().map(|s| s.to_string_lossy().to_string()))
        .unwrap_or_else(|| "Untitled game".to_string());
    let install_dir = path.parent().map(|p| p.to_string_lossy().to_string());
    conn.execute(
        "INSERT INTO games (title, platform, platform_id, install_dir, exe_path, launch_kind,
                launch_target, launch_args, working_dir, installed, date_added)
         VALUES (?1, 'standalone', ?2, ?3, ?4, 'exe', ?4, ?5, ?6, 1, ?7)",
        params![
            title,
            platform_id,
            install_dir,
            input.exe_path,
            input.args.clone().unwrap_or_default().trim(),
            input.working_dir.clone().filter(|w| !w.trim().is_empty()),
            now_rfc3339()
        ],
    )?;
    get_game(conn, conn.last_insert_rowid())
}

fn clean(s: String) -> Option<String> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

pub fn update_game(conn: &Connection, id: i64, patch: GamePatch) -> AppResult<Game> {
    let mut g = get_game(conn, id)?;
    if let Some(t) = patch.title.and_then(clean) {
        g.title = t;
    }
    if let Some(v) = patch.description {
        g.description = clean(v);
    }
    if let Some(v) = patch.developer {
        g.developer = clean(v);
    }
    if let Some(v) = patch.publisher {
        g.publisher = clean(v);
    }
    if let Some(v) = patch.release_date {
        g.release_date = clean(v);
    }
    if let Some(v) = patch.genres {
        g.genres = clean(v);
    }
    if let Some(v) = patch.notes {
        g.notes = clean(v);
    }
    if let Some(v) = patch.working_dir {
        g.working_dir = clean(v);
    }
    if let Some(v) = patch.launch_args {
        g.launch_args = v.trim().to_string();
    }
    if let Some(v) = patch.env_vars {
        g.env_vars = v.trim().to_string();
    }
    if let Some(v) = patch.launch_target {
        if g.launch_kind == "exe" {
            let v = v.trim().to_string();
            if !Path::new(&v).is_file() {
                return Err(AppError::msg("The executable path does not point to a file"));
            }
            g.exe_path = Some(v.clone());
            g.launch_target = v;
        }
    }
    conn.execute(
        "UPDATE games SET title=?1, description=?2, developer=?3, publisher=?4, release_date=?5,
                genres=?6, notes=?7, working_dir=?8, launch_args=?9, env_vars=?10,
                exe_path=?11, launch_target=?12 WHERE id=?13",
        params![
            g.title,
            g.description,
            g.developer,
            g.publisher,
            g.release_date,
            g.genres,
            g.notes,
            g.working_dir,
            g.launch_args,
            g.env_vars,
            g.exe_path,
            g.launch_target,
            id
        ],
    )?;
    get_game(conn, id)
}

pub fn set_flag(conn: &Connection, id: i64, flag: &str, value: bool) -> AppResult<Game> {
    let sql = match flag {
        "favorite" => "UPDATE games SET favorite = ?1 WHERE id = ?2",
        "hidden" => "UPDATE games SET hidden = ?1 WHERE id = ?2",
        _ => return Err(AppError::msg("Unknown game flag")),
    };
    conn.execute(sql, params![value, id])?;
    get_game(conn, id)
}

pub fn set_rating(conn: &Connection, id: i64, rating: Option<i64>) -> AppResult<Game> {
    if let Some(r) = rating {
        if !(1..=5).contains(&r) {
            return Err(AppError::msg("Rating must be between 1 and 5"));
        }
    }
    conn.execute("UPDATE games SET rating = ?1 WHERE id = ?2", params![rating, id])?;
    get_game(conn, id)
}

pub fn set_cover(conn: &Connection, id: i64, path: &str, source: &str) -> AppResult<()> {
    conn.execute(
        "UPDATE games SET cover_path = ?1, metadata_source = ?2 WHERE id = ?3",
        params![path, source, id],
    )?;
    Ok(())
}

pub fn remove_game(conn: &Connection, id: i64) -> AppResult<()> {
    conn.execute("DELETE FROM games WHERE id = ?1", [id])?;
    Ok(())
}

// ---------- collections ----------

pub fn list_collections(conn: &Connection) -> AppResult<Vec<Collection>> {
    let mut st = conn.prepare(
        "SELECT c.id, c.name, c.description, c.created_at,
                (SELECT COUNT(*) FROM collection_games cg WHERE cg.collection_id = c.id)
         FROM collections c ORDER BY c.name COLLATE NOCASE",
    )?;
    let rows = st.query_map([], |r| {
        Ok(Collection {
            id: r.get(0)?,
            name: r.get(1)?,
            description: r.get(2)?,
            created_at: r.get(3)?,
            game_count: r.get(4)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn create_collection(conn: &Connection, name: &str) -> AppResult<()> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::msg("Give the collection a name"));
    }
    conn.execute(
        "INSERT INTO collections (name, created_at) VALUES (?1, ?2)",
        params![name, now_rfc3339()],
    )
    .map_err(|e| match e {
        rusqlite::Error::SqliteFailure(f, _) if f.code == rusqlite::ErrorCode::ConstraintViolation => {
            AppError::msg("A collection with that name already exists")
        }
        other => AppError::Db(other),
    })?;
    Ok(())
}

pub fn delete_collection(conn: &Connection, id: i64) -> AppResult<()> {
    conn.execute("DELETE FROM collections WHERE id = ?1", [id])?;
    Ok(())
}

pub fn add_to_collection(conn: &Connection, collection_id: i64, game_id: i64) -> AppResult<()> {
    conn.execute(
        "INSERT OR IGNORE INTO collection_games (collection_id, game_id, position)
         VALUES (?1, ?2, COALESCE((SELECT MAX(position) + 1 FROM collection_games WHERE collection_id = ?1), 0))",
        params![collection_id, game_id],
    )?;
    Ok(())
}

pub fn remove_from_collection(conn: &Connection, collection_id: i64, game_id: i64) -> AppResult<()> {
    conn.execute(
        "DELETE FROM collection_games WHERE collection_id = ?1 AND game_id = ?2",
        params![collection_id, game_id],
    )?;
    Ok(())
}

pub fn collection_game_ids(conn: &Connection, collection_id: i64) -> AppResult<Vec<i64>> {
    let mut st = conn.prepare(
        "SELECT game_id FROM collection_games WHERE collection_id = ?1 ORDER BY position",
    )?;
    let rows = st.query_map([collection_id], |r| r.get(0))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn collections_for_game(conn: &Connection, game_id: i64) -> AppResult<Vec<i64>> {
    let mut st = conn.prepare("SELECT collection_id FROM collection_games WHERE game_id = ?1")?;
    let rows = st.query_map([game_id], |r| r.get(0))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

// ---------- play sessions ----------

pub fn open_session(conn: &Connection, game_id: i64) -> AppResult<i64> {
    let now = now_rfc3339();
    conn.execute(
        "INSERT INTO play_sessions (game_id, started_at, ended_at, duration_seconds, is_open)
         VALUES (?1, ?2, ?2, 0, 1)",
        params![game_id, now],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn heartbeat_session(conn: &Connection, session_id: i64, seconds: i64) -> AppResult<()> {
    conn.execute(
        "UPDATE play_sessions SET duration_seconds = ?1, ended_at = ?2 WHERE id = ?3 AND is_open = 1",
        params![seconds, now_rfc3339(), session_id],
    )?;
    Ok(())
}

pub fn close_session(conn: &Connection, session_id: i64, game_id: i64, seconds: i64) -> AppResult<()> {
    let now = now_rfc3339();
    let changed = conn.execute(
        "UPDATE play_sessions SET duration_seconds = ?1, ended_at = ?2, is_open = 0
         WHERE id = ?3 AND is_open = 1",
        params![seconds, now, session_id],
    )?;
    if changed > 0 {
        conn.execute(
            "UPDATE games SET playtime_seconds = playtime_seconds + ?1, last_played = ?2 WHERE id = ?3",
            params![seconds, now, game_id],
        )?;
    }
    Ok(())
}

/// After a crash or forced shutdown, sessions are still flagged open. Their last
/// heartbeat duration is credited once and the session is closed.
pub fn recover_open_sessions(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "UPDATE games SET
             playtime_seconds = playtime_seconds +
                 (SELECT COALESCE(SUM(duration_seconds), 0) FROM play_sessions
                   WHERE game_id = games.id AND is_open = 1),
             last_played = COALESCE(
                 (SELECT MAX(ended_at) FROM play_sessions WHERE game_id = games.id AND is_open = 1),
                 last_played)
         WHERE id IN (SELECT game_id FROM play_sessions WHERE is_open = 1);
         UPDATE play_sessions SET is_open = 0 WHERE is_open = 1;",
    )?;
    Ok(())
}

pub fn list_sessions(conn: &Connection, game_id: i64) -> AppResult<Vec<PlaySession>> {
    let mut st = conn.prepare(
        "SELECT id, game_id, started_at, ended_at, duration_seconds, is_open
         FROM play_sessions WHERE game_id = ?1 ORDER BY started_at DESC LIMIT 50",
    )?;
    let rows = st.query_map([game_id], |r| {
        Ok(PlaySession {
            id: r.get(0)?,
            game_id: r.get(1)?,
            started_at: r.get(2)?,
            ended_at: r.get(3)?,
            duration_seconds: r.get(4)?,
            is_open: r.get(5)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

// ---------- preferences ----------

pub fn get_pref(conn: &Connection, key: &str) -> AppResult<Option<String>> {
    Ok(conn
        .query_row("SELECT value FROM user_preferences WHERE key = ?1", [key], |r| r.get(0))
        .optional()?)
}

pub fn set_pref(conn: &Connection, key: &str, value: &str) -> AppResult<()> {
    conn.execute(
        "INSERT INTO user_preferences (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

/// Returns all preferences except secrets.
pub fn all_prefs(conn: &Connection) -> AppResult<HashMap<String, String>> {
    let mut st = conn.prepare("SELECT key, value FROM user_preferences WHERE key NOT LIKE '%\\_key' ESCAPE '\\'")?;
    let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    Ok(rows.collect::<Result<HashMap<_, _>, _>>()?)
}

// ---------- activity ----------

pub fn log_activity(conn: &Connection, kind: &str, level: &str, message: &str) -> AppResult<()> {
    conn.execute(
        "INSERT INTO activity_log (ts, kind, level, message) VALUES (?1, ?2, ?3, ?4)",
        params![now_rfc3339(), kind, level, message],
    )?;
    conn.execute(
        "DELETE FROM activity_log WHERE id <= (SELECT MAX(id) FROM activity_log) - 1000",
        [],
    )?;
    Ok(())
}

pub fn list_activity(conn: &Connection) -> AppResult<Vec<ActivityEntry>> {
    let mut st = conn.prepare(
        "SELECT id, ts, kind, level, message FROM activity_log ORDER BY id DESC LIMIT 200",
    )?;
    let rows = st.query_map([], |r| {
        Ok(ActivityEntry {
            id: r.get(0)?,
            ts: r.get(1)?,
            kind: r.get(2)?,
            level: r.get(3)?,
            message: r.get(4)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Connection {
        let mut c = Connection::open_in_memory().unwrap();
        crate::database::configure(&c).unwrap();
        crate::database::migrate(&mut c).unwrap();
        c
    }

    fn sample(pid: &str) -> DiscoveredGame {
        DiscoveredGame {
            platform: "steam",
            platform_id: pid.to_string(),
            title: "Test Game".into(),
            install_dir: Some("C:\\Games\\Test".into()),
            exe_path: None,
            launch_kind: "uri",
            launch_target: format!("steam://rungameid/{pid}"),
            working_dir: None,
            installed: true,
        }
    }

    #[test]
    fn migrations_are_idempotent() {
        let mut c = db();
        crate::database::migrate(&mut c).unwrap();
        let v: i64 = c.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(v, 1);
    }

    #[test]
    fn rescanning_does_not_duplicate_or_overwrite_edits() {
        let c = db();
        assert!(upsert_discovered(&c, &sample("10")).unwrap());
        let id = list_games(&c).unwrap()[0].id;
        update_game(&c, id, GamePatch { title: Some("My Title".into()), ..Default::default() }).unwrap();
        assert!(!upsert_discovered(&c, &sample("10")).unwrap());
        let games = list_games(&c).unwrap();
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].title, "My Title");
    }

    #[test]
    fn missing_games_are_marked_not_installed() {
        let c = db();
        upsert_discovered(&c, &sample("1")).unwrap();
        upsert_discovered(&c, &sample("2")).unwrap();
        let seen: HashSet<String> = ["1".to_string()].into_iter().collect();
        assert_eq!(mark_missing(&c, "steam", &seen).unwrap(), 1);
        let games = list_games(&c).unwrap();
        assert_eq!(games.iter().filter(|g| g.installed).count(), 1);
    }

    #[test]
    fn playtime_is_credited_once() {
        let c = db();
        upsert_discovered(&c, &sample("1")).unwrap();
        let gid = list_games(&c).unwrap()[0].id;
        let sid = open_session(&c, gid).unwrap();
        close_session(&c, sid, gid, 120).unwrap();
        close_session(&c, sid, gid, 120).unwrap(); // second close must be ignored
        assert_eq!(get_game(&c, gid).unwrap().playtime_seconds, 120);
    }

    #[test]
    fn crashed_sessions_are_recovered_once() {
        let c = db();
        upsert_discovered(&c, &sample("1")).unwrap();
        let gid = list_games(&c).unwrap()[0].id;
        let sid = open_session(&c, gid).unwrap();
        heartbeat_session(&c, sid, 300).unwrap();
        recover_open_sessions(&c).unwrap();
        recover_open_sessions(&c).unwrap();
        assert_eq!(get_game(&c, gid).unwrap().playtime_seconds, 300);
    }

    #[test]
    fn removing_a_game_cleans_up_children() {
        let c = db();
        upsert_discovered(&c, &sample("1")).unwrap();
        let gid = list_games(&c).unwrap()[0].id;
        create_collection(&c, "Backlog").unwrap();
        let cid = list_collections(&c).unwrap()[0].id;
        add_to_collection(&c, cid, gid).unwrap();
        open_session(&c, gid).unwrap();
        remove_game(&c, gid).unwrap();
        assert!(collection_game_ids(&c, cid).unwrap().is_empty());
        assert!(list_sessions(&c, gid).unwrap().is_empty());
    }

    #[test]
    fn duplicate_collection_names_are_rejected() {
        let c = db();
        create_collection(&c, "RPG").unwrap();
        assert!(create_collection(&c, "rpg").is_err());
    }
}
