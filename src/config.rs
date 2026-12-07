use std::path::PathBuf;
use std::time::Duration;

use serde::Deserialize;

/// User configuration, read from `$XDG_CONFIG_HOME/inlinegit/config.toml`
/// (falling back to `~/.config/inlinegit/config.toml`).
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Watch the working tree and refresh automatically.
    pub watch: bool,
    /// How long to wait after the last filesystem event before refreshing.
    pub refresh_debounce_ms: u64,
    /// Lines of context shown around each diff hunk.
    pub context_lines: u32,
    /// Colour palette: VS Code Dark+ or the terminal's own colours.
    pub theme: ThemeKind,
    /// Diff layout: auto (side-by-side on wide terminals), inline, or
    /// side-by-side.
    pub diff_mode: DiffMode,
}

#[derive(Debug, Clone, Copy, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum DiffMode {
    #[default]
    Auto,
    Inline,
    SideBySide,
}

#[derive(Debug, Clone, Copy, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeKind {
    #[default]
    Vscode,
    Terminal,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            watch: true,
            refresh_debounce_ms: 300,
            context_lines: 3,
            theme: ThemeKind::Vscode,
            diff_mode: DiffMode::Auto,
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let Some(path) = config_path() else {
            return Self::default();
        };
        let Ok(text) = std::fs::read_to_string(&path) else {
            return Self::default();
        };
        match toml::from_str(&text) {
            Ok(config) => config,
            Err(err) => {
                eprintln!("inlinegit: ignoring {}: {err}", path.display());
                Self::default()
            }
        }
    }

    pub fn debounce(&self) -> Duration {
        Duration::from_millis(self.refresh_debounce_ms)
    }
}

fn config_path() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME") {
        return Some(PathBuf::from(dir).join("inlinegit").join("config.toml"));
    }
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join(".config")
            .join("inlinegit")
            .join("config.toml"),
    )
}
