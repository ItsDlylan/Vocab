//! Which Claude login each project uses. Claude Code keeps every login in its own folder.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Projects inside `folder` use the login kept in `claude`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    pub folder: PathBuf,
    pub claude: PathBuf,
}

/// The login folder for a project, or None for the default one. The closest rule wins.
pub fn pick(rules: &[Rule], project: &Path) -> Option<PathBuf> {
    // Resolve links and "..", so a project can't look like it is somewhere else.
    let real = |p: &Path| fs::canonicalize(p).unwrap_or_else(|_| p.into());
    let project = real(project);
    rules
        .iter()
        .filter(|r| project.starts_with(real(&r.folder)))
        .max_by_key(|r| real(&r.folder).components().count())
        .map(|r| r.claude.clone())
}

/// Extra logins on this Mac, such as ~/.claude-work.
pub fn available(home: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(home)
        .into_iter()
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(".claude-")))
        .filter(|p| p.join(".claude.json").is_file())
        .collect();
    found.sort();
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_closest_folder_decides() {
        let root = std::env::temp_dir().join(format!("vocab-logins-{}", std::process::id()));
        for dir in ["work/app", "work/own/app", "workshop", ".claude-work", ".claude-empty"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        fs::write(root.join(".claude-work/.claude.json"), "{}").unwrap();
        let rule = |folder: &str, claude: &str| Rule { folder: root.join(folder), claude: claude.into() };
        let rules = [rule("work", "/w"), rule("work/own", "/o")];

        assert_eq!(pick(&rules, &root.join("work/app")), Some("/w".into()));
        assert_eq!(pick(&rules, &root.join("work/own/app")), Some("/o".into()));
        assert_eq!(pick(&rules, &root.join("workshop")), None); // Not inside "work".
        assert_eq!(pick(&rules, &root.join("workshop/../work/app")), Some("/w".into()));
        assert_eq!(available(&root), [root.join(".claude-work")]);
        fs::remove_dir_all(root).unwrap();
    }
}
