//! Adds the prompt hook and the /sharpen skill to Claude Code, and takes them out again.

use crate::{hook, logins};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// Our copy of this program. It sits in the app's data folder, so moving or rebuilding the app can't break the hook.
const PROGRAM: &str = "vocab-hook";
/// How to recognize our own hook and skill.
const OURS: &str = "com.itsdlylan.vocab";
const EVENT: &str = "UserPromptSubmit";
const SKILL: &str = include_str!("sharpen.md");

/// The real files behind every Claude login. Logins often share one through links, and it must be changed once.
fn shared(home: &Path, name: &str) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    for login in [vec![home.join(".claude")], logins::available(home)].concat().iter().filter(|l| l.is_dir()) {
        let path = login.join(name);
        let real = fs::canonicalize(&path).unwrap_or(path);
        if !found.contains(&real) {
            found.push(real);
        }
    }
    found
}

fn quoted(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', r"'\''"))
}

pub fn connected(home: &Path) -> bool {
    let files = shared(home, "settings.json");
    !files.is_empty() && files.iter().all(|f| fs::read_to_string(f).is_ok_and(|t| t.contains(&format!("{OURS}/{PROGRAM}"))))
}

pub fn connect(home: &Path, dir: &Path) -> Result<(), String> {
    let files = shared(home, "settings.json");
    if files.is_empty() {
        return Err("Claude Code hasn't been set up on this Mac yet.".into());
    }
    let skills: Vec<PathBuf> = shared(home, "skills").iter().map(|s| s.join("sharpen/SKILL.md")).collect();
    if let Some(taken) = skills.iter().find(|s| fs::read_to_string(s).is_ok_and(|t| !t.contains(OURS))) {
        return Err(format!("You already have a skill at {}. Rename it, then try again.", taken.display()));
    }
    // Read them all first, so a file we can't read stops this before anything changes.
    let read = files.iter().map(|f| Ok((f, load(f)?))).collect::<Result<Vec<_>, String>>()?;

    copy_program(dir)?;
    let program = quoted(&dir.join(PROGRAM));
    // Does nothing if the program is gone. In the background, so prompts never wait for it.
    let ours = json!({ "hooks": [{ "type": "command", "command": format!("[ -x {program} ] && {program} hook || true"), "async": true, "timeout": 10 }] });
    for (i, (file, settings)) in read.into_iter().enumerate() {
        if let Ok(before) = fs::read(file) {
            let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
            fs::write(dir.join(format!("claude-settings-{stamp}-{i}.json")), before).map_err(|e| format!("Couldn't back up Claude's settings: {e}"))?;
        }
        write(file, &with_hook(settings, Some(ours.clone()))?)?;
    }
    let text = SKILL.replace("{{words}}", &quoted(&dir.join(hook::WORD_LIST)));
    for skill in skills {
        fs::create_dir_all(skill.parent().unwrap()).and_then(|()| fs::write(&skill, &text)).map_err(|e| format!("Couldn't add /sharpen: {e}"))?;
    }
    Ok(())
}

pub fn disconnect(home: &Path, dir: &Path) -> Result<(), String> {
    for file in shared(home, "settings.json").iter().filter(|f| f.is_file()) {
        write(file, &with_hook(load(file)?, None)?)?;
    }
    for skill in shared(home, "skills").iter().map(|s| s.join("sharpen/SKILL.md")) {
        if fs::read_to_string(&skill).is_ok_and(|t| t.contains(OURS)) {
            fs::remove_file(&skill).map_err(|e| format!("Couldn't remove /sharpen: {e}"))?;
            let _ = fs::remove_dir(skill.parent().unwrap()); // Unless something else is in there.
        }
    }
    let _ = fs::remove_file(dir.join(PROGRAM));
    Ok(())
}

/// Swapped in whole: macOS kills a program whose file changes under it.
pub fn copy_program(dir: &Path) -> Result<(), String> {
    let temp = dir.join(format!("{PROGRAM}.tmp"));
    std::env::current_exe()
        .and_then(|exe| fs::copy(exe, &temp))
        .and_then(|_| fs::rename(&temp, dir.join(PROGRAM)))
        .map_err(|e| format!("Couldn't set up the hook: {e}"))
}

fn load(file: &Path) -> Result<Value, String> {
    let text = match fs::read_to_string(file) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(json!({})),
        text => text.map_err(|e| format!("Couldn't read {}: {e}", file.display()))?,
    };
    serde_json::from_str(&text).map_err(|e| format!("{} isn't valid JSON, so it was left alone: {e}", file.display()))
}

/// The same settings with our hook replaced, or removed if `ours` is None. Everyone else's stays.
fn with_hook(mut settings: Value, ours: Option<Value>) -> Result<Value, String> {
    let odd = || "Claude's settings have an unexpected shape, so they were left alone.".to_string();
    let root = settings.as_object_mut().ok_or_else(odd)?;
    if ours.is_none() && !root.contains_key("hooks") {
        return Ok(settings);
    }
    let hooks = root.entry("hooks").or_insert_with(|| json!({})).as_object_mut().ok_or_else(odd)?;
    let groups = hooks.entry(EVENT).or_insert_with(|| json!([])).as_array_mut().ok_or_else(odd)?;
    let is_ours = |h: &Value| h["command"].as_str().is_some_and(|c| c.contains(&format!("{OURS}/{PROGRAM}")));
    groups.retain(|g| !g["hooks"].as_array().is_some_and(|l| !l.is_empty() && l.iter().all(is_ours)));
    groups.extend(ours);
    if groups.is_empty() {
        hooks.shift_remove(EVENT);
    }
    if hooks.is_empty() {
        root.shift_remove("hooks");
    }
    Ok(settings)
}

/// Through a temporary file beside it, so Claude never reads half of it.
fn write(file: &Path, settings: &Value) -> Result<(), String> {
    let temp = file.with_extension("json.vocab-tmp");
    let save = || -> std::io::Result<()> {
        fs::write(&temp, serde_json::to_string_pretty(settings)? + "\n")?;
        if let Ok(now) = fs::metadata(file) {
            fs::set_permissions(&temp, now.permissions())?;
        }
        fs::rename(&temp, file)
    };
    save().map_err(|e| format!("Couldn't change {}: {e}", file.display()))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    const BEFORE: &str = r#"{
  "model": "opus",
  "hooks": {
    "Stop": [],
    "UserPromptSubmit": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "~/notify.sh"
          }
        ]
      }
    ]
  },
  "zeta": 1,
  "alpha": "é"
}
"#;

    #[test]
    fn adds_one_hook_through_links_and_takes_it_out_cleanly() {
        let home = std::env::temp_dir().join(format!("vocab-claude-code-{}", std::process::id()));
        let dir = home.join("Library/Application Support/com.itsdlylan.vocab");
        for d in [dir.clone(), home.join(".claude"), home.join(".claude-work"), home.join("skills/other")] {
            fs::create_dir_all(d).unwrap();
        }
        fs::write(home.join(".claude-work/.claude.json"), "{}").unwrap();
        let file = home.join(".claude/settings.json");
        fs::write(&file, BEFORE).unwrap();
        symlink(&file, home.join(".claude-work/settings.json")).unwrap();
        symlink(home.join("skills"), home.join(".claude/skills")).unwrap();
        symlink(home.join(".claude/skills"), home.join(".claude-work/skills")).unwrap();
        assert!(!connected(&home));

        connect(&home, &dir).unwrap();
        connect(&home, &dir).unwrap(); // Again changes nothing.
        assert!(connected(&home));
        assert!(fs::symlink_metadata(home.join(".claude-work/settings.json")).unwrap().is_symlink());
        let after = load(&file).unwrap();
        let groups = after["hooks"][EVENT].as_array().unwrap();
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0]["hooks"][0]["command"], "~/notify.sh");
        assert_eq!(groups[1]["hooks"][0]["async"], true);
        let skill = fs::read_to_string(home.join("skills/sharpen/SKILL.md")).unwrap();
        assert!(skill.contains("Application Support/com.itsdlylan.vocab/words.md'`") && !skill.contains("{{"));

        disconnect(&home, &dir).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), BEFORE);
        assert!(!home.join("skills/sharpen").exists() && home.join("skills/other").exists());

        fs::create_dir_all(home.join("skills/sharpen")).unwrap();
        fs::write(home.join("skills/sharpen/SKILL.md"), "mine").unwrap();
        assert!(connect(&home, &dir).unwrap_err().contains("already have a skill"));
        fs::remove_dir_all(home.join("skills/sharpen")).unwrap();
        fs::write(&file, "{ broken").unwrap();
        assert!(connect(&home, &dir).unwrap_err().contains("left alone"));
        assert_eq!(fs::read_to_string(&file).unwrap(), "{ broken");
        fs::remove_dir_all(home).unwrap();
    }
}
