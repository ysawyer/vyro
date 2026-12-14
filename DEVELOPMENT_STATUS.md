# VYRO development status

Last updated: v0.2.0. The Rust backend compiled on Windows after the first round of fixes; the v0.2.0 additions below have not been compiled yet.

## Honest build status

| Area | Status |
| --- | --- |
| Frontend typecheck, unit tests, production build | Verified (TypeScript, Vitest, `vite build` all pass) |
| Rust backend | **Written but not compiled or run by the author.** First `cargo build` may surface compile errors that need fixing. Unit tests exist but have not been executed. |
| Windows installer | Not built yet. Use `npm run tauri build` or the GitHub Actions workflow. |
| Any real launcher | **Not tested against a real Steam, Epic or GOG install.** Parsers are tested only against hand-written fixtures. |

## Implemented

- Tauri 2 app shell, frameless window with custom title bar, collapsible sidebar, global search (Ctrl+K)
- SQLite database with versioned migrations, foreign keys, indexes
- Library: grid (virtualized) and list views, sorting, platform and hidden filters, adjustable cover size
- Game page: details, edit metadata, launch arguments, working directory, environment variables, executable path, favorites, rating, hide, remove from VYRO
- Collections: create, delete, add/remove games
- Discovery: Steam (library folders and app manifests), Epic Games (launcher manifests), GOG (registry), standalone games added by hand; rescans never duplicate games or overwrite edits; games missing from a scan are marked not installed
- Launching: launcher URIs for Steam and Epic (allow-listed), direct executables with separate arguments (no shell)
- Playtime: process matching by install folder, session history, capped sleep gaps, crash recovery, no double counting
- Artwork: SteamGridDB covers (Steam App ID lookup, or exact-title match for others), cached locally, API key from Settings
- Settings: accent color, cover size, API key, open data folder, database backup, clear cover cache
- Activity log of scans, launches, downloads and errors
- First-launch SteamGridDB key gate (key is verified against SteamGridDB before it is saved); key shown as dots in Settings
- Install button for not-installed Steam and Epic games (opens the launcher's own install dialog)
- Window and taskbar icon recolors with the accent color
- CI workflow that builds the installer on a Windows runner, plus a tag-triggered release workflow

## Install limitations

- Install only works for games VYRO already knows about (found by an earlier scan, then uninstalled). Games you own but have **never installed** are not in the library, because Steam and Epic keep ownership online and VYRO never asks for launcher credentials. Listing them would need the Steam Web API (user-supplied key and Steam ID) and Epic has no public equivalent.
- GOG, and other launchers, have no install action yet.
- VYRO cannot see install progress; scan again after the launcher finishes.
- The icon of the installed `.exe` file (Explorer, Start menu shortcut) stays the default amber; only the running window and taskbar icon follow the accent color.

## Not implemented

These were in the specification and are **not built**. Nothing in the UI pretends otherwise.

- Platforms: Xbox / Microsoft Store, Ubisoft Connect, EA App, Battle.net, Riot, Rockstar, Amazon Games, itch.io, Minecraft, emulators (listed as "Not supported yet" on the Platforms page)
- IGDB and other metadata providers; descriptions, developers, genres and screenshots are manual only
- Alternative cover selection, artwork locking UI, background/logo/icon art, screenshots
- Pause/cancel scans, custom scan folders and exclusions, review-before-import, automatic detection of new installs
- Duplicate merge UI
- Drag-and-drop ordering, smart collections, custom tags
- Update detection, install/uninstall through launchers
- Controller support, Big Picture mode
- Discord Rich Presence
- Performance monitoring and FPS
- Cloud saves
- News feed
- Tray, start with Windows, language, UI scaling, library export/import and database restore
- Portable build, ARM64 build, frontend component tests

## Known limitations and deviations from the spec

- **rusqlite instead of SQLx.** Chosen for simpler, lower-risk synchronous access from a single connection. SQLx can replace it later behind `database/repositories.rs`.
- **API key stored in the local SQLite database** (not shown back in the UI), not in Windows Credential Manager.
- **Tables not created yet:** platforms, installations, game_metadata, artwork, screenshots, launch_profiles, scan_history, notifications, cloud_save_backups. Add them as new migrations when features need them.
- Playtime for launcher-started games depends on the game running from inside its install folder. Games started outside VYRO are not tracked.
- GOG games are launched directly by their executable rather than through Galaxy.
- Games that need administrator rights cannot be started (VYRO never elevates).
- Rust formatting (`cargo fmt`) and clippy have not been run.

## Suggested next steps

1. Run the CI workflow or `npm run tauri build` and fix any Rust compile errors.
2. Test discovery and launching on a machine with Steam, Epic and GOG installed.
3. Add Ubisoft, EA, Battle.net and Riot integrations (each is a new file implementing `Integration`).
4. Add scan folders and exclusions, then the review-before-import flow.
