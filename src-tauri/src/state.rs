use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;

use crate::errors::{AppError, AppResult};

pub struct AppState {
    pub db: Mutex<Connection>,
    pub data_dir: PathBuf,
    /// Game ids that currently have a playtime tracker running (prevents double counting).
    pub tracking: Mutex<HashSet<i64>>,
}

impl AppState {
    pub fn init(data_dir: PathBuf) -> AppResult<Self> {
        for sub in [
            "database",
            "artwork",
            "screenshots",
            "cache",
            "logs",
            "backups",
            "settings",
            "metadata",
        ] {
            std::fs::create_dir_all(data_dir.join(sub))?;
        }
        let conn = crate::database::open(&data_dir.join("database").join("vyro.db"))?;
        Ok(Self {
            db: Mutex::new(conn),
            data_dir,
            tracking: Mutex::new(HashSet::new()),
        })
    }

    pub fn conn(&self) -> AppResult<MutexGuard<'_, Connection>> {
        self.db
            .lock()
            .map_err(|_| AppError::msg("database lock was poisoned; restart VYRO"))
    }

    pub fn artwork_dir(&self) -> PathBuf {
        self.data_dir.join("artwork")
    }
}
