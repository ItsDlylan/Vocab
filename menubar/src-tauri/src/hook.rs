//! Notices the owner's words in prompts they type to Claude Code.
//!
//! Claude Code runs this for every prompt. It stays on this Mac, prints nothing (Claude would read it),
//! and keeps only which word was used and when. The prompt itself is never stored or sent.

use crate::server::Server;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::path::Path;
use std::sync::Mutex;

/// Longer than anyone types; most likely pasted text that wasn't marked as such.
const MAX_TYPED: usize = 4000;
/// Uses this soon after /sharpen were prompted by it.
const SHARPEN_WINDOW: i64 = 60 * 60;

const WORDS: &str = "words.json";
/// The same words as a list, for /sharpen.
pub const WORD_LIST: &str = "words.md";
const USES: &str = "uses.jsonl";
const SENDING: &str = "uses.sending.jsonl";
const SHARPENED: &str = "sharpened";

#[derive(Debug, Deserialize)]
struct Word {
    id: i64,
    term: String,
    definition: String,
    phrases: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Use {
    term_id: i64,
    /// Unix seconds.
    at: i64,
    prompted: bool,
}

/// Read the hook's input and note any words. Problems stay silent: a word missed is better than a prompt disturbed.
pub fn run() {
    // Claude started by a program, such as this app's own checks, isn't the owner typing.
    if std::env::var("CLAUDE_CODE_ENTRYPOINT").is_ok_and(|e| e.starts_with("sdk")) {
        return;
    }
    let Some(dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)) else { return };
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() {
        return;
    }
    if let Some(prompt) = serde_json::from_str::<Value>(&input).ok().as_ref().and_then(|v| v["prompt"].as_str()) {
        let _ = note(&dir, prompt, chrono::Utc::now().timestamp());
    }
}

fn note(dir: &Path, prompt: &str, now: i64) -> std::io::Result<()> {
    if prompt.trim_start().starts_with("/sharpen") {
        return fs::write(dir.join(SHARPENED), now.to_string());
    }
    let Some(typed) = typed(prompt) else { return Ok(()) };
    let words: Vec<Word> = serde_json::from_slice(&fs::read(dir.join(WORDS))?)?;
    let prompted = fs::read_to_string(dir.join(SHARPENED))
        .ok()
        .and_then(|t| t.parse::<i64>().ok())
        .is_some_and(|at| (0..SHARPEN_WINDOW).contains(&(now - at)));

    let mut lines = String::new();
    for term_id in used(&typed, &words) {
        lines += &serde_json::to_string(&Use { term_id, at: now, prompted })?;
        lines.push('\n');
    }
    if lines.is_empty() {
        return Ok(());
    }
    // One write, so sessions running side by side can't mix their lines.
    fs::OpenOptions::new().append(true).create(true).open(dir.join(USES))?.write_all(lines.as_bytes())
}

/// What the owner typed, without pasted text, code and editor context. None if nobody typed it.
fn typed(prompt: &str) -> Option<String> {
    let mut text = prompt.to_string();
    for (open, close) in [("<pasted_content", "</pasted_content"), ("<ide_", "</ide_"), ("<system-reminder", "</system-reminder"), ("```", "```")] {
        text = without(&text, open, close);
    }
    let text = text.trim();
    // Reports from subagents and messages from other sessions arrive as tags or with this opening.
    let from_a_program = text.starts_with('<') || text.starts_with("Another Claude session");
    (!text.is_empty() && !from_a_program && text.len() <= MAX_TYPED).then(|| text.to_string())
}

/// Cut each stretch from `open` to the end of `close`. One left open runs to the end.
fn without(text: &str, open: &str, close: &str) -> String {
    let mut kept = String::new();
    let mut rest = text;
    while let Some(start) = rest.find(open) {
        kept.push_str(&rest[..start]);
        kept.push(' ');
        let inside = &rest[start + open.len()..];
        let Some(end) = inside.find(close) else { return kept };
        let after = &inside[end + close.len()..];
        rest = if close.starts_with('<') { after.find('>').map_or("", |i| &after[i + 1..]) } else { after };
    }
    kept + rest
}

fn used(text: &str, words: &[Word]) -> Vec<i64> {
    let text = format!(" {} ", plain(text));
    let has = |phrase: &str| {
        let phrase = plain(phrase);
        !phrase.is_empty() && (text.contains(&format!(" {phrase} ")) || text.contains(&format!(" {phrase}s ")))
    };
    words.iter().filter(|w| w.phrases.iter().any(|p| has(p))).map(|w| w.id).collect()
}

/// Lowercase words with single spaces, so "Trim-sheet," matches "trim sheet".
fn plain(text: &str) -> String {
    let spaced: String = text.chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    spaced.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Save the words for the hook and /sharpen to read.
pub fn save_words(dir: &Path, answer: &Value) -> Result<(), String> {
    let words = Vec::<Word>::deserialize(&answer["words"]).map_err(|e| format!("Vocab sent words this app can't read: {e}"))?;
    let list: String = words.iter().map(|w| format!("- {}: {}\n", w.term, w.definition)).collect();
    let write = |name: &str, text: &str| {
        let temp = dir.join(format!("{name}.tmp"));
        fs::write(&temp, text).and_then(|()| fs::rename(&temp, dir.join(name))).map_err(|e| format!("Couldn't save your words: {e}"))
    };
    write(WORDS, &answer["words"].to_string())?;
    write(WORD_LIST, &list)
}

/// Forget the words and any uses not sent yet.
pub fn clear(dir: &Path) {
    for name in [WORDS, WORD_LIST, USES, SENDING, SHARPENED] {
        let _ = fs::remove_file(dir.join(name));
    }
}

/// Send the uses noted since last time. They stay on disk until the server has them; it ignores repeats.
pub fn send_uses(dir: &Path, server: &Server) -> Result<(), String> {
    static SENDER: Mutex<()> = Mutex::new(());
    let _one = SENDER.lock().unwrap();
    let sending = dir.join(SENDING);
    if !sending.exists() {
        match fs::rename(dir.join(USES), &sending) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            result => result.map_err(|e| e.to_string())?,
        }
    }
    for batch in read_uses(&fs::read_to_string(&sending).map_err(|e| e.to_string())?).chunks(500) {
        server.uses(&json!(batch))?;
    }
    fs::remove_file(&sending).map_err(|e| e.to_string())
}

/// One use per word per hour is plenty; the server keeps one a day.
fn read_uses(lines: &str) -> Vec<Use> {
    let mut seen = HashSet::new();
    lines
        .lines()
        .filter_map(|line| serde_json::from_str::<Use>(line).ok())
        .filter(|u| seen.insert((u.term_id, u.at / 3600, u.prompted)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words() -> Vec<Word> {
        let word = |id, term: &str, phrases: &[&str]| Word {
            id,
            term: term.into(),
            definition: "d".into(),
            phrases: phrases.iter().map(|p| p.to_string()).collect(),
        };
        vec![word(1, "Trim sheet", &["Trim sheet", "trimsheet"]), word(2, "Idempotent", &["Idempotent"]), word(3, "Schema", &[])]
    }

    #[test]
    fn finds_whole_words_in_any_form_of_spacing() {
        let find = |text| used(text, &words());
        assert_eq!(find("Put it on one TRIM-SHEET, and make the job\nidempotent."), [1, 2]);
        assert_eq!(find("two trim sheets"), [1]);
        assert_eq!(find("trim the sheet; a schema; nonidempotent"), [] as [i64; 0]);
    }

    #[test]
    fn reads_only_what_was_typed() {
        let left = |p| typed(p).map(|t| used(&t, &words()));
        assert_eq!(left("Fix this <pasted_content id=\"a1\">\nidempotent\n</pasted_content id=\"a1\"> with a trim sheet"), Some(vec![1]));
        assert_eq!(left("<ide_selection>idempotent</ide_selection>\nadd a trim sheet"), Some(vec![1]));
        assert_eq!(left("Why?\n```\nidempotent\n```\ntrim sheet"), Some(vec![1]));
        assert_eq!(left("```\nidempotent"), None);
        for sent in ["<task-notification>idempotent</task-notification>", "<teammate-message from=\"x\">idempotent", "Another Claude session sent: idempotent", ""] {
            assert_eq!(left(sent), None, "{sent}");
        }
        assert_eq!(left(&"idempotent ".repeat(500)), None);
    }

    #[test]
    fn keeps_the_word_and_time_but_never_the_prompt() {
        let dir = std::env::temp_dir().join(format!("vocab-hook-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let answer = json!({ "words": [{ "id": 7, "term": "Idempotent", "definition": "Safe to repeat.", "phrases": ["Idempotent"] }] });
        save_words(&dir, &answer).unwrap();
        assert_eq!(fs::read_to_string(dir.join(WORD_LIST)).unwrap(), "- Idempotent: Safe to repeat.\n");

        note(&dir, "nothing here", 1000).unwrap();
        assert!(!dir.join(USES).exists());
        note(&dir, "make my secret job idempotent", 1000).unwrap();
        note(&dir, "/sharpen idempotent", 2000).unwrap();
        note(&dir, "idempotent", 2100).unwrap();
        note(&dir, "idempotent", 2000 + SHARPEN_WINDOW).unwrap();
        let saved = fs::read_to_string(dir.join(USES)).unwrap();
        assert!(!saved.contains("secret"));
        let found: Vec<_> = saved.lines().map(|l| serde_json::from_str::<Use>(l).unwrap()).map(|u| (u.term_id, u.at, u.prompted)).collect();
        assert_eq!(found, [(7, 1000, false), (7, 2100, true), (7, 5600, false)]);
        assert_eq!(read_uses(&format!("{saved}{saved}broken\n")).len(), 3);

        clear(&dir);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
        fs::remove_dir(dir).unwrap();
    }
}
