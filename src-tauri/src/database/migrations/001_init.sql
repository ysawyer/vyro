CREATE TABLE games (
    id               INTEGER PRIMARY KEY AUTOINCREMENT,
    title            TEXT NOT NULL,
    platform         TEXT NOT NULL,
    platform_id      TEXT,
    description      TEXT,
    developer        TEXT,
    publisher        TEXT,
    release_date     TEXT,
    genres           TEXT,
    install_dir      TEXT,
    exe_path         TEXT,
    launch_kind      TEXT NOT NULL DEFAULT 'exe' CHECK (launch_kind IN ('exe', 'uri')),
    launch_target    TEXT NOT NULL,
    launch_args      TEXT NOT NULL DEFAULT '',
    working_dir      TEXT,
    env_vars         TEXT NOT NULL DEFAULT '',
    installed        INTEGER NOT NULL DEFAULT 1,
    favorite         INTEGER NOT NULL DEFAULT 0,
    hidden           INTEGER NOT NULL DEFAULT 0,
    playtime_seconds INTEGER NOT NULL DEFAULT 0,
    last_played      TEXT,
    date_added       TEXT NOT NULL,
    rating           INTEGER CHECK (rating IS NULL OR (rating BETWEEN 1 AND 5)),
    notes            TEXT,
    cover_path       TEXT,
    cover_locked     INTEGER NOT NULL DEFAULT 0,
    metadata_source  TEXT,
    UNIQUE (platform, platform_id)
);
CREATE INDEX idx_games_title ON games (title COLLATE NOCASE);
CREATE INDEX idx_games_platform ON games (platform);
CREATE INDEX idx_games_last_played ON games (last_played);

CREATE TABLE collections (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    name        TEXT NOT NULL UNIQUE COLLATE NOCASE,
    description TEXT,
    created_at  TEXT NOT NULL
);

CREATE TABLE collection_games (
    collection_id INTEGER NOT NULL REFERENCES collections (id) ON DELETE CASCADE,
    game_id       INTEGER NOT NULL REFERENCES games (id) ON DELETE CASCADE,
    position      INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (collection_id, game_id)
);
CREATE INDEX idx_collection_games_game ON collection_games (game_id);

CREATE TABLE play_sessions (
    id               INTEGER PRIMARY KEY AUTOINCREMENT,
    game_id          INTEGER NOT NULL REFERENCES games (id) ON DELETE CASCADE,
    started_at       TEXT NOT NULL,
    ended_at         TEXT,
    duration_seconds INTEGER NOT NULL DEFAULT 0,
    is_open          INTEGER NOT NULL DEFAULT 1
);
CREATE INDEX idx_sessions_game ON play_sessions (game_id, started_at);

CREATE TABLE user_preferences (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE activity_log (
    id      INTEGER PRIMARY KEY AUTOINCREMENT,
    ts      TEXT NOT NULL,
    kind    TEXT NOT NULL,
    level   TEXT NOT NULL CHECK (level IN ('info', 'warn', 'error')),
    message TEXT NOT NULL
);
