//! Platform integrations. Each platform implements [`Integration`] with its own
//! detection logic; nothing is shared except the trait.

pub mod epic;
pub mod gog;
pub mod steam;

use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct DiscoveredGame {
    pub platform: &'static str,
    pub platform_id: String,
    pub title: String,
    pub install_dir: Option<String>,
    pub exe_path: Option<String>,
    /// "uri" (opened through the platform launcher) or "exe" (started directly).
    pub launch_kind: &'static str,
    pub launch_target: String,
    pub working_dir: Option<String>,
    pub installed: bool,
}

pub trait Integration: Send + Sync {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    /// Where the platform is installed, or None when it is not present.
    fn detect(&self) -> Option<PathBuf>;
    /// Reads local manifests / registry entries. Never touches the network.
    fn discover(&self) -> Result<Vec<DiscoveredGame>, String>;
}

pub fn all() -> Vec<Box<dyn Integration>> {
    vec![Box::new(steam::Steam), Box::new(epic::Epic), Box::new(gog::Gog)]
}

/// Platforms on the roadmap that have no implementation yet. Shown honestly in the UI.
pub const PLANNED: &[(&str, &str)] = &[
    ("xbox", "Xbox / Microsoft Store"),
    ("ubisoft", "Ubisoft Connect"),
    ("ea", "EA App"),
    ("battlenet", "Battle.net"),
    ("riot", "Riot Games"),
    ("rockstar", "Rockstar Games"),
    ("amazon", "Amazon Games"),
    ("itch", "itch.io"),
    ("minecraft", "Minecraft"),
    ("emulators", "Emulators"),
];
