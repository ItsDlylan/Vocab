//! Requests to the Laravel app.

use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Duration;

/// The parts of a study snapshot that Rust uses. The panel gets the full JSON.
#[derive(Deserialize)]
struct Peek {
    card: Option<Card>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Card {
    pub term: String,
    pub definition: String,
    pub mode: String,
}

pub fn card(snapshot: &Value) -> Option<Card> {
    Peek::deserialize(snapshot).ok()?.card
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

    pub fn review(&self, id: i64, knew: bool) -> Result<Value, String> {
        self.send("POST", &format!("terms/{id}/review"), Some(json!({ "knew": knew })))
    }

    /// Record a real use, with the prompt it was used in if known.
    pub fn mark_used(&self, id: i64, prompt: Option<&str>) -> Result<Value, String> {
        self.send("POST", &format!("terms/{id}/used"), Some(json!({ "body": prompt })))
    }

    /// Ask the Grok bot for words. An empty topic lets it choose.
    pub fn ask_grok(&self, topic: &str, count: u8) -> Result<Value, String> {
        self.send("POST", "ask", Some(json!({ "topic": topic, "count": count })))
    }

    fn send(&self, method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(15)))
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
        // Any website can answer with JSON; make sure this is a snapshot.
        value.get("streak").is_some().then_some(value).ok_or("No Vocab app was found at this address.".into())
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
        let next = server.review(id, true).unwrap();
        assert_eq!(next["recent"][0]["id"], id);
        assert_ne!(next["card"]["id"], id);
        assert_eq!(server.mark_used(id, Some("A real prompt")).unwrap()["recent"][0]["used_today"], true);
        assert!(card(&next).is_some());
        assert_eq!(server.ask_grok("", 5).unwrap_err(), "Connect the Grok webhook in Settings first.");

        let wrong = Server::new(&env("VOCAB_URL"), "wrong").unwrap();
        assert!(wrong.snapshot(false).unwrap_err().contains("didn't accept this key"));
        let down = Server::new("http://127.0.0.1:9", "k").unwrap();
        assert!(down.snapshot(false).unwrap_err().contains("Can't reach"));
    }
}
