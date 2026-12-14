use std::path::{Path, PathBuf};

use super::{DiscoveredGame, Integration};
use crate::windows_reg;

pub struct Steam;

impl Steam {
    fn install_path() -> Option<PathBuf> {
        windows_reg::hkcu_string(r"Software\Valve\Steam", "SteamPath")
            .map(PathBuf::from)
            .filter(|p| p.exists())
            .or_else(|| {
                windows_reg::hklm_string(r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath")
                    .map(PathBuf::from)
                    .filter(|p| p.exists())
            })
    }
}

impl Integration for Steam {
    fn id(&self) -> &'static str {
        "steam"
    }
    fn name(&self) -> &'static str {
        "Steam"
    }
    fn detect(&self) -> Option<PathBuf> {
        Self::install_path()
    }

    fn discover(&self) -> Result<Vec<DiscoveredGame>, String> {
        let root = Self::install_path().ok_or("Steam is not installed")?;
        let mut libraries = vec![root.clone()];
        let vdf = root.join("steamapps").join("libraryfolders.vdf");
        if let Ok(text) = std::fs::read_to_string(&vdf) {
            for p in parse_library_paths(&text) {
                if !libraries.iter().any(|l| same_path(l, &p)) {
                    libraries.push(p);
                }
            }
        }

        let mut games = Vec::new();
        for lib in libraries {
            let Ok(entries) = std::fs::read_dir(lib.join("steamapps")) else {
                continue;
            };
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if !(name.starts_with("appmanifest_") && name.ends_with(".acf")) {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(entry.path()) else {
                    continue;
                };
                if let Some(mut g) = parse_app_manifest(&text, &lib) {
                    if let Some(dir) = &g.install_dir {
                        g.installed = g.installed && Path::new(dir).exists();
                    }
                    games.push(g);
                }
            }
        }
        Ok(games)
    }
}

fn same_path(a: &Path, b: &Path) -> bool {
    let n = |p: &Path| p.to_string_lossy().to_lowercase().replace('/', "\\").trim_end_matches('\\').to_string();
    n(a) == n(b)
}

/// Splits one VDF line into its quoted tokens, handling backslash escapes.
fn quoted_tokens(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quote = false;
    let mut esc = false;
    for c in line.chars() {
        if in_quote {
            if esc {
                cur.push(match c {
                    'n' => '\n',
                    't' => '\t',
                    other => other,
                });
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                out.push(std::mem::take(&mut cur));
                in_quote = false;
            } else {
                cur.push(c);
            }
        } else if c == '"' {
            in_quote = true;
        }
    }
    out
}

/// Library folders from `libraryfolders.vdf` (new and legacy layouts).
pub fn parse_library_paths(vdf: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for line in vdf.lines() {
        let t = quoted_tokens(line);
        if t.len() != 2 {
            continue;
        }
        let is_path_key = t[0].eq_ignore_ascii_case("path");
        let legacy = !t[0].is_empty()
            && t[0].chars().all(|c| c.is_ascii_digit())
            && t[1].contains(['\\', '/']);
        if is_path_key || legacy {
            out.push(PathBuf::from(&t[1]));
        }
    }
    out
}

/// Parses one `appmanifest_*.acf` file. `library` is the Steam library root.
pub fn parse_app_manifest(acf: &str, library: &Path) -> Option<DiscoveredGame> {
    let (mut appid, mut name, mut installdir, mut flags) = (None, None, None, None);
    for line in acf.lines() {
        let t = quoted_tokens(line);
        if t.len() != 2 {
            continue;
        }
        match t[0].to_ascii_lowercase().as_str() {
            "appid" if appid.is_none() => appid = Some(t[1].clone()),
            "name" if name.is_none() => name = Some(t[1].clone()),
            "installdir" if installdir.is_none() => installdir = Some(t[1].clone()),
            "stateflags" if flags.is_none() => flags = t[1].parse::<u32>().ok(),
            _ => {}
        }
    }
    let (appid, name, installdir) = (appid?, name?, installdir?);
    if appid == "228980"
        || name.starts_with("Steamworks Common")
        || name.starts_with("Proton ")
        || name.starts_with("Steam Linux Runtime")
    {
        return None;
    }
    let dir = library.join("steamapps").join("common").join(&installdir);
    Some(DiscoveredGame {
        platform: "steam",
        launch_target: format!("steam://rungameid/{appid}"),
        platform_id: appid,
        title: name,
        install_dir: Some(dir.to_string_lossy().to_string()),
        exe_path: None,
        launch_kind: "uri",
        working_dir: None,
        // StateFlags bit 4 means "fully installed".
        installed: flags.map(|f| f & 4 == 4).unwrap_or(false),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const VDF: &str = r#""libraryfolders"
{
	"0"
	{
		"path"		"C:\\Program Files (x86)\\Steam"
		"apps"
		{
			"228980"		"123456"
		}
	}
	"1"
	{
		"path"		"D:\\SteamLibrary"
	}
}"#;

    #[test]
    fn reads_library_paths() {
        let paths = parse_library_paths(VDF);
        assert_eq!(paths.len(), 2);
        assert_eq!(paths[0], PathBuf::from(r"C:\Program Files (x86)\Steam"));
        assert_eq!(paths[1], PathBuf::from(r"D:\SteamLibrary"));
    }

    #[test]
    fn reads_legacy_library_paths() {
        let vdf = "\"LibraryFolders\"\n{\n\t\"TimeNextStatsReport\"\t\"1\"\n\t\"1\"\t\"E:\\\\Games\\\\Steam\"\n}";
        assert_eq!(parse_library_paths(vdf), vec![PathBuf::from(r"E:\Games\Steam")]);
    }

    #[test]
    fn parses_app_manifest() {
        let acf = "\"AppState\"\n{\n\t\"appid\"\t\t\"1245620\"\n\t\"name\"\t\t\"ELDEN RING\"\n\t\"StateFlags\"\t\t\"4\"\n\t\"installdir\"\t\t\"ELDEN RING\"\n}";
        let g = parse_app_manifest(acf, Path::new(r"D:\SteamLibrary")).unwrap();
        assert_eq!(g.platform_id, "1245620");
        assert_eq!(g.title, "ELDEN RING");
        assert_eq!(g.launch_target, "steam://rungameid/1245620");
        assert!(g.installed);
    }

    #[test]
    fn partially_installed_games_are_not_marked_installed() {
        let acf = "\"AppState\"\n{\n\"appid\" \"10\"\n\"name\" \"X\"\n\"StateFlags\" \"1026\"\n\"installdir\" \"X\"\n}";
        assert!(!parse_app_manifest(acf, Path::new("C:\\")).unwrap().installed);
    }

    #[test]
    fn skips_steam_tooling() {
        let acf = "\"AppState\"\n{\n\"appid\" \"228980\"\n\"name\" \"Steamworks Common Redistributables\"\n\"StateFlags\" \"4\"\n\"installdir\" \"Steamworks Shared\"\n}";
        assert!(parse_app_manifest(acf, Path::new("C:\\")).is_none());
    }
}
