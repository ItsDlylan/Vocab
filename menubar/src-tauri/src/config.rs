//! What the menu bar app remembers on this Mac. Words and progress live on the server.

use crate::{daily, logins};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const HOUR: i64 = 60 * 60;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub server: String,
    pub key: String,
    /// Hours between reminders; 0 turns them off.
    pub reminder_hours: i64,
    /// Show how many cards are due beside the icon.
    #[serde(alias = "word_in_menu_bar")]
    pub due_in_menu_bar: bool,
    /// Project folders added by hand; AgentCanvas workspaces are read from AgentCanvas.
    pub projects: Vec<String>,
    /// The project used last.
    pub project: String,
    /// Whether to look for a place to use a word in that project every day.
    pub daily: bool,
    pub check: daily::Progress,
    /// Folders whose projects use another Claude login.
    pub logins: Vec<logins::Rule>,
    /// Unix seconds.
    pub last_reminder: i64,
    #[serde(skip)]
    path: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: String::new(),
            key: String::new(),
            reminder_hours: 2,
            due_in_menu_bar: true,
            projects: Vec::new(),
            project: String::new(),
            daily: true,
            check: daily::Progress::default(),
            logins: Vec::new(),
            last_reminder: 0,
            path: PathBuf::new(),
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Result<Self, String> {
        let config: Self = match fs::read_to_string(path) {
            Ok(json) => serde_json::from_str(&json).map_err(|e| format!("Couldn't read {}: {e}", path.display()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(e) => return Err(e.to_string()),
        };
        Ok(Self { path: path.into(), ..config })
    }

    /// Written to a temporary file first, so a crash can't leave half a config.
    pub fn save(&self) -> Result<(), String> {
        let write = || -> std::io::Result<()> {
            let temp = self.path.with_extension("tmp");
            let mut options = fs::OpenOptions::new();
            options.write(true).create(true).truncate(true);
            // The file holds the key, so only this user may read it.
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
            options.open(&temp)?.write_all(&serde_json::to_vec_pretty(self)?)?;
            fs::rename(&temp, &self.path)
        };
        write().map_err(|e| format!("Couldn't save settings: {e}"))
    }

    pub fn connected(&self) -> bool {
        !self.server.is_empty()
    }

    pub fn login_for(&self, project: &str) -> Option<PathBuf> {
        logins::pick(&self.logins, Path::new(project))
    }

    /// Reminders go out between 9:00 and 20:59, `hour` being the local hour.
    pub fn reminder_due(&self, now: i64, hour: u32) -> bool {
        self.reminder_hours > 0 && (9..21).contains(&hour) && now - self.last_reminder >= self.reminder_hours * HOUR
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reminders_respect_interval_hours_and_off() {
        let mut c = Config { last_reminder: 1_000_000, ..Config::default() };
        assert!(!c.reminder_due(1_000_000 + 2 * HOUR - 1, 10));
        assert!(c.reminder_due(1_000_000 + 2 * HOUR, 9));
        assert!(c.reminder_due(1_000_000 + 2 * HOUR, 20));
        assert!(!c.reminder_due(1_000_000 + 2 * HOUR, 8));
        assert!(!c.reminder_due(1_000_000 + 2 * HOUR, 21));
        c.reminder_hours = 0;
        assert!(!c.reminder_due(i64::MAX, 10));
    }

    #[test]
    fn saves_privately_and_loads_back() {
        let dir = std::env::temp_dir().join(format!("vocab-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        let mut config = Config::load(&path).unwrap();
        assert!(!config.connected());
        config.server = "https://example.com".into();
        config.save().unwrap();
        assert_eq!(Config::load(&path).unwrap(), config);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        }
        fs::remove_dir_all(dir).unwrap();
    }
}
