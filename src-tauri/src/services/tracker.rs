use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tauri::{AppHandle, Emitter, Manager};

use crate::database::repositories as repo;
use crate::errors::AppResult;
use crate::models::Game;
use crate::services::log_activity;
use crate::state::AppState;

const START_TIMEOUT: Duration = Duration::from_secs(120);
const POLL: Duration = Duration::from_secs(3);
/// Consecutive polls without a matching process before a session ends.
/// Gives launchers time to hand over between processes.
const MISSED_POLLS_TO_END: u32 = 3;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionEvent {
    game_id: i64,
    active: bool,
}

fn norm(p: &Path) -> String {
    p.to_string_lossy().to_lowercase().replace('/', "\\")
}

fn norm_dir(p: &Path) -> String {
    let mut s = norm(p);
    if !s.ends_with('\\') {
        s.push('\\');
    }
    s
}

/// Starts tracking a play session in the background. A game is a match when a
/// process runs from inside its install folder (or is the process VYRO spawned).
pub fn start(app: AppHandle, game: Game, pid: Option<u32>) {
    let root: Option<PathBuf> = game
        .install_dir
        .clone()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            (game.launch_kind == "exe")
                .then(|| Path::new(&game.launch_target).parent().map(Path::to_path_buf))
                .flatten()
        });
    if root.is_none() && pid.is_none() {
        log_activity(
            &app,
            "playtime",
            "warn",
            &format!("{}: playtime cannot be tracked (no install folder known)", game.title),
        );
        return;
    }
    {
        let state = app.state::<AppState>();
        let lock = state.tracking.lock();
        let Ok(mut tracking) = lock else { return };
        if !tracking.insert(game.id) {
            return; // already being tracked
        }
    }
    thread::spawn(move || {
        let result = run(&app, &game, root, pid);
        {
            let state = app.state::<AppState>();
            let lock = state.tracking.lock();
            if let Ok(mut tracking) = lock {
                tracking.remove(&game.id);
            }
        }
        let _ = app.emit("session-state", SessionEvent { game_id: game.id, active: false });
        if let Err(e) = result {
            log_activity(&app, "playtime", "error", &format!("{}: {e}", game.title));
        }
    });
}

fn run(app: &AppHandle, game: &Game, root: Option<PathBuf>, pid: Option<u32>) -> AppResult<()> {
    let kind = || ProcessRefreshKind::new().with_exe(UpdateKind::OnlyIfNotSet);
    let root_norm = root.as_deref().map(norm_dir);
    let mut sys = System::new();

    let is_running = |sys: &System| -> bool {
        sys.processes().iter().any(|(p, proc_)| {
            if pid == Some(p.as_u32()) {
                return true;
            }
            match (&root_norm, proc_.exe()) {
                (Some(r), Some(exe)) => norm(exe).starts_with(r.as_str()),
                _ => false,
            }
        })
    };

    // Phase 1: wait for the game process to appear (launchers can take a while).
    let deadline = Instant::now() + START_TIMEOUT;
    loop {
        sys.refresh_processes_specifics(ProcessesToUpdate::All, true, kind());
        if is_running(&sys) {
            break;
        }
        if Instant::now() > deadline {
            log_activity(
                app,
                "playtime",
                "warn",
                &format!("{}: no game process detected, playtime not recorded", game.title),
            );
            return Ok(());
        }
        thread::sleep(Duration::from_secs(2));
    }

    let session_id = {
        let state = app.state::<AppState>();
        let conn = state.conn()?;
        repo::open_session(&conn, game.id)?
    };
    let _ = app.emit("session-state", SessionEvent { game_id: game.id, active: true });

    // Phase 2: count only time during which the process is actually alive. A long
    // gap between polls (sleep/hibernate) is capped so it never inflates playtime.
    let mut active: i64 = 0;
    let mut last = Instant::now();
    let mut missed = 0u32;
    loop {
        thread::sleep(POLL);
        let now = Instant::now();
        let delta = now.duration_since(last).as_secs() as i64;
        last = now;
        sys.refresh_processes_specifics(ProcessesToUpdate::All, true, kind());
        if is_running(&sys) {
            missed = 0;
            active += delta.min(10);
            let state = app.state::<AppState>();
            let conn = state.conn()?;
            repo::heartbeat_session(&conn, session_id, active)?;
        } else {
            missed += 1;
            if missed >= MISSED_POLLS_TO_END {
                break;
            }
        }
    }

    let state = app.state::<AppState>();
    let conn = state.conn()?;
    repo::close_session(&conn, session_id, game.id, active)?;
    let _ = repo::log_activity(
        &conn,
        "playtime",
        "info",
        &format!("{}: session ended after {} min", game.title, active / 60),
    );
    Ok(())
}
