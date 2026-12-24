//! Requests to the Laravel app.

use crate::claude::{GoodFit, Term};
use crate::trial::{Round, Trial};
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Duration;

/// The parts of a study snapshot that Rust uses. The panel gets the full JSON.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Study {
    pub card: Option<Card>,
    /// Reviews waiting now.
    pub due: u32,
}

/// The question on a card. The answer stays on the server.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Card {
    pub cue: Cue,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Cue {
    pub kind: String,
    pub text: String,
}

pub fn study(snapshot: &Value) -> Study {
    Study::deserialize(snapshot).unwrap_or_default()
}

#[derive(Clone)]
pub struct Server {
    pub url: String,
    pub key: String,
}

impl Server {
    pub fn new(url: &str, key: &str) -> Result<Self, String> {
        let url = url.trim().trim_end_matches('/');
        let url = if url.contains("://") { url.to_string() } else { format!("https://{url}") };
        let host = url.split("://").nth(1).unwrap_or("").split(['/', ':']).next().unwrap_or("");
        let local = matches!(host, "localhost" | "127.0.0.1") || host.ends_with(".test");
        // The key travels with every request, so plain http stays on this machine.
        if host.is_empty() || !(url.starts_with("https://") || (local && url.starts_with("http://"))) {
            return Err("The address must start with https://".into());
        }
        Ok(Self { url, key: key.trim().into() })
    }

    pub fn snapshot(&self, extra: bool) -> Result<Value, String> {
        self.send("GET", if extra { "study?extra=1" } else { "study" }, None)
    }

    /// Check a typed answer. An empty one means "show me".
    /// `hints` counts the hints shown.
    pub fn answer(&self, id: i64, answer: &str, hints: u8) -> Result<Value, String> {
        let body = json!({ "answer": answer, "hinted": hints > 0, "hints": hints });
        self.fetch("POST", &format!("terms/{id}/answer"), Some(body), "result")
    }

    /// Start a new word once its lesson is done.
    pub fn learn(&self, id: i64) -> Result<Value, String> {
        self.fetch("POST", &format!("terms/{id}/learn"), Some(json!({})), "saved")
    }

    /// Keep a prompt written while studying.
    pub fn practice(&self, id: i64, body: &str) -> Result<Value, String> {
        self.fetch("POST", &format!("terms/{id}/practice"), Some(json!({ "body": body })), "saved")
    }

    /// The words to look for in prompts.
    pub fn words(&self) -> Result<Value, String> {
        self.fetch("GET", "words", None, "words")
    }

    /// Report words found in prompts: which and when, nothing else.
    pub fn uses(&self, uses: &Value) -> Result<Value, String> {
        self.fetch("POST", "uses", Some(json!({ "uses": uses })), "recorded")
    }

    /// Keep the result of steering Claude with the owner's own prompt.
    pub fn steered(&self, id: i64, body: &str, round: &Round) -> Result<Value, String> {
        let body = json!({ "body": body, "tries": round.tries, "hits": round.hits, "vague_hits": round.vague_hits });
        self.send("POST", &format!("terms/{id}/steer"), Some(body))
    }

    /// Record a real use, with the prompt it was used in if known.
    pub fn mark_used(&self, id: i64, prompt: Option<&str>) -> Result<Value, String> {
        self.send("POST", &format!("terms/{id}/used"), Some(json!({ "body": prompt })))
    }

    /// Ask the Grok bot for words. An empty topic lets it choose.
    pub fn ask_grok(&self, topic: &str, count: u8) -> Result<Value, String> {
        self.send("POST", "ask", Some(json!({ "topic": topic, "count": count })))
    }

    /// The words worth looking for in a project today.
    pub fn candidates(&self) -> Result<Vec<Term>, String> {
        let answer = self.fetch("GET", "candidates", None, "candidates")?;
        Vec::deserialize(&answer["candidates"]).map_err(|e| format!("Vocab sent words this app can't read: {e}"))
    }

    /// Keep a place Claude found. `origin` is "daily" or "asked".
    pub fn suggest(&self, id: i64, origin: &str, project: &str, fit: &GoodFit) -> Result<Value, String> {
        let body = json!({ "origin": origin, "project": project, "place": fit.place, "why": fit.why, "prompt": fit.prompt });
        self.send("POST", &format!("terms/{id}/suggestions"), Some(body))
    }

    /// Keep the result of testing a word on Claude. Answers with all its results summed.
    pub fn trial(&self, id: i64, trial: &Trial) -> Result<Value, String> {
        self.fetch("POST", &format!("terms/{id}/trial"), Some(json!(trial)), "trial")
    }

    /// Every study request answers with a snapshot.
    fn send(&self, method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
        self.fetch(method, path, body, "used_days")
    }

    fn fetch(&self, method: &str, path: &str, body: Option<Value>, expect: &str) -> Result<Value, String> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            // A sleeping server takes about 10 seconds to wake.
            .timeout_global(Some(Duration::from_secs(40)))
            .max_redirects(0)
            .http_status_as_error(false)
            .build()
            .into();
        let url = format!("{}/api/{path}", self.url);
        let auth = format!("Bearer {}", self.key);
        let result = match (method, body) {
            ("POST", Some(body)) => agent
                .post(&url)
                .header("Authorization", &auth)
                .header("Accept", "application/json")
                .send_json(body),
            _ => agent.get(&url).header("Authorization", &auth).header("Accept", "application/json").call(),
        };
        let mut response = result.map_err(|_| "Can't reach the Vocab server. Check your connection.".to_string())?;
        match response.status().as_u16() {
            200..=299 => {}
            401 | 403 => return Err("Vocab didn't accept this key. Create a new one in the web app.".into()),
            404 => return Err("No Vocab app was found at this address.".into()),
            // Laravel explains validation problems in words meant for people.
            422 => {
                let body: Value = response.body_mut().read_json().unwrap_or_default();
                return Err(body["message"].as_str().unwrap_or("Vocab couldn't accept that.").into());
            }
            code => return Err(format!("The Vocab server had a problem (error {code}).")),
        }
        let value: Value = response
            .body_mut()
            .read_json()
            .map_err(|_| "No Vocab app was found at this address.".to_string())?;
        // Any website can answer with JSON; make sure this is ours.
        value.get(expect).is_some().then_some(value).ok_or("No Vocab app was found at this address.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_must_be_safe_for_a_key() {
        let url = |u: &str| Server::new(u, "k").map(|s| s.url);
        assert_eq!(url("vocab.example.com/").unwrap(), "https://vocab.example.com");
        assert_eq!(url("http://127.0.0.1:8000").unwrap(), "http://127.0.0.1:8000");
        assert_eq!(url("http://vocab.test").unwrap(), "http://vocab.test");
        for bad in ["http://example.com", "http://localhost.evil.com", "ftp://x", ""] {
            assert!(url(bad).is_err(), "{bad}");
        }
    }

    /// Runs against a real server: VOCAB_URL=... VOCAB_KEY=... cargo test -- --ignored
    #[test]
    #[ignore]
    fn talks_to_laravel() {
        let env = |name| std::env::var(name).unwrap();
        let server = Server::new(&env("VOCAB_URL"), &env("VOCAB_KEY")).unwrap();
        let first = server.snapshot(false).unwrap();
        let id = first["card"]["id"].as_i64().unwrap();
        assert!(study(&first).card.is_some());
        let words = server.words().unwrap();
        let word = words["words"].as_array().unwrap().iter().find(|w| w["id"] == id).unwrap();
        let term = word["term"].as_str().unwrap();
        assert_eq!(first["card"]["lesson"]["term"], term);
        let answered = server.answer(id, term, 0).unwrap();
        assert_eq!((answered["result"].as_str(), answered["term"]["term"].as_str()), (Some("correct"), Some(term)));
        server.learn(id).unwrap();
        server.practice(id, "Mine").unwrap();
        let next = server.mark_used(id, Some("A real prompt")).unwrap();
        assert_eq!(next["used_days"], 1);
        assert_ne!(next["card"]["id"], id);
        assert_eq!(server.candidates().unwrap()[0].id, id);
        let fit = GoodFit { place: "a.rs".into(), why: "w".into(), prompt: "p".into() };
        server.suggest(id, "daily", "Shop", &fit).unwrap();
        let r = String::from("r");
        let trial = Trial { model: "haiku".into(), tries: 3, vague_hits: 0, word_hits: 3, plain_hits: 2, vague_reply: r.clone(), word_reply: r.clone(), plain_reply: r.clone() };
        assert_eq!(server.trial(id, &trial).unwrap()["trial"]["word_hits"], 3);
        server.steered(id, "Mine", &Round { tries: 3, hits: 2, vague_hits: 0, reply: r.clone(), vague_reply: r }).unwrap();

        let dir = std::env::temp_dir().join(format!("vocab-live-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        crate::hook::save_words(&dir, &words).unwrap();
        let other = words["words"].as_array().unwrap().iter().find(|w| w["id"] != id).unwrap();
        std::fs::write(dir.join("uses.jsonl"), format!("{{\"term_id\":{},\"at\":1700000000,\"prompted\":false}}\n", other["id"])).unwrap();
        crate::hook::send_uses(&dir, &server).unwrap();
        assert!(!dir.join("uses.jsonl").exists() && !dir.join("uses.sending.jsonl").exists());
        assert_eq!(server.snapshot(false).unwrap()["points"], 50);
        std::fs::remove_dir_all(dir).unwrap();
        assert_eq!(server.ask_grok("", 5).unwrap_err(), "Connect the Grok webhook in Settings first.");

        let wrong = Server::new(&env("VOCAB_URL"), "wrong").unwrap();
        assert!(wrong.snapshot(false).unwrap_err().contains("didn't accept this key"));
        let down = Server::new("http://127.0.0.1:9", "k").unwrap();
        assert!(down.snapshot(false).unwrap_err().contains("Can't reach"));
    }
}
