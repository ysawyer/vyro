# VYRO

A unified Windows game launcher built with Tauri 2, Rust, React and SQLite. It finds the games you
already have installed, puts them in one library, launches them, and tracks playtime.

See [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md) for exactly what works, what is untested, and what is not built yet.

## Requirements (Windows 10 22H2 / Windows 11, x64)

1. [Node.js 20+](https://nodejs.org)
2. [Rust](https://rustup.rs) (stable, MSVC toolchain)
3. Visual Studio Build Tools with the "Desktop development with C++" workload
4. Microsoft Edge WebView2 (already included in Windows 11 and current Windows 10)

## Build and run

```powershell
npm install
npm run tauri dev        # development window with hot reload
npm run tauri build      # installer: src-tauri\target\release\bundle\nsis\VYRO_0.2.0_x64-setup.exe
```

Checks:

```powershell
npm run typecheck
npm test
cargo test --manifest-path src-tauri/Cargo.toml
```

The first Rust build downloads and compiles all crates and takes several minutes.
After it succeeds, commit the generated `src-tauri/Cargo.lock`.

### Building without installing anything

Push to GitHub. `.github/workflows/build.yml` builds on a Windows runner and attaches the installer
as a downloadable artifact (Actions tab, latest run, "VYRO-installer").

### Publishing an installer on GitHub

Push a version tag and `.github/workflows/release.yml` builds the installer and attaches it to a GitHub Release:

```powershell
git tag v0.2.0
git push origin v0.2.0
```

## Using VYRO

- **First launch**: VYRO asks for a free SteamGridDB API key and verifies it before opening the library.

- **Scan for games**: Home or Platforms page. Steam, Epic Games and GOG are detected automatically.
- **Add game**: any `.exe`, `.bat` or `.cmd` file, with optional launch arguments.
- **Install**: a game that is in your library but not installed shows an Install button that opens Steam or Epic's install dialog.
- **Covers**: change the key in Settings if needed, then use "Download missing covers" or "Fetch cover" on a game page.
- **Playtime**: recorded while a game started from VYRO is running.

Data lives in `%APPDATA%\VYRO\` (database, artwork, backups). Removing a game from VYRO never deletes game files or saves.

## Project layout

```
src/                 React + TypeScript frontend (pages, components, Zustand store)
src-tauri/src/
  commands/          Tauri commands (the only surface the frontend can call)
  integrations/      One module per launcher (steam, epic, gog)
  services/          discovery, launcher, playtime tracker, artwork
  database/          SQLite connection, migrations, repositories
  windows_reg.rs     Registry helpers
```

Adding a launcher: implement the `Integration` trait in `src-tauri/src/integrations/`, register it in `all()`,
and add manifest fixtures to its unit tests.

## Troubleshooting

- **Scan finds nothing**: open the Platforms page. "Not found" means VYRO could not locate that launcher's files.
- **A game will not start**: check the Activity page for the exact error. Games that require administrator rights cannot be started by VYRO, which never elevates.
- **No playtime recorded**: VYRO matches game processes by install folder. The Activity page logs a warning when none is detected within two minutes.
- **Cover download fails**: confirm the SteamGridDB key in Settings. Non-Steam games need an exact title match; edit the title and retry.
