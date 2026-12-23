use laravel::db::{Condition, Json};
use laravel::model::{HasMany, model};
use laravel::time::Timestamp;
use serde_json::{Value, json};

use super::{Review, Suggestion, TermUse, Trial};
use crate::config::vocab::LEARNED_DAYS;
use crate::services::images;

#[model]
pub struct Term {
    pub id: i64,
    #[serde(skip)]
    pub user_id: i64,
    pub term: String,
    #[serde(skip)]
    pub key: String,
    pub topic: Option<String>,
    pub category: Option<String>,
    pub definition: String,
    pub effect: Option<String>,
    pub weak_prompt: Option<String>,
    pub prompt: String,
    pub situations: Option<Json<Vec<String>>>,
    pub accept: Option<Json<Vec<String>>>,
    pub also: Option<Json<Vec<String>>>,
    #[default]
    pub common: bool,
    pub picture: Option<String>,
    pub picture_note: Option<String>,
    /// A generated image's file name. Clients get its address.
    #[serde(serialize_with = "address")]
    pub image: Option<String>,
    pub source_title: Option<String>,
    pub source_url: Option<String>,
    pub origin: String,
    pub status: String,
    pub level: Option<i64>,
    pub resume_level: Option<i64>,
    #[default]
    pub held_days: i64,
    pub due_at: Option<Timestamp>,
    pub introduced_at: Option<Timestamp>,
    pub reviewed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub uses: HasMany<TermUse>,
    #[has_many]
    pub reviews: HasMany<Review>,
    #[has_many]
    pub trials: HasMany<Trial>,
    #[has_many]
    pub suggestions: HasMany<Suggestion>,
}

impl Term {
    pub const INBOX: &str = "inbox";
    pub const ACTIVE: &str = "active";
    pub const SKIPPED: &str = "skipped";

    pub fn key_for(term: &str) -> String {
        squish(term).to_lowercase().chars().take(120).collect()
    }

    pub fn is_active() -> Condition {
        Self::status.eq(Self::ACTIVE)
    }

    /// Recalled unaided after a long enough gap, and not missed since.
    pub fn is_learned() -> Condition {
        Self::held_days.ge(LEARNED_DAYS)
    }

    pub fn situation(&self, index: usize) -> Option<&str> {
        list(&self.situations).get(index).map(String::as_str)
    }

    pub fn accepted(&self) -> &[String] {
        list(&self.accept)
    }

    pub fn alternatives(&self) -> &[String] {
        list(&self.also)
    }

    /// Everything to show once the word is out in the open. Needs `trials` loaded.
    pub fn reveal(&self) -> Value {
        json!({
            "id": self.id,
            "term": self.term,
            "topic": self.topic,
            "category": self.category,
            "definition": self.definition,
            "effect": self.effect,
            "picture": self.picture,
            "picture_note": self.picture_note,
            "image": self.image.as_deref().map(images::address),
            "weak_prompt": self.weak_prompt,
            "prompt": self.prompt,
            "source_title": self.source_title,
            "source_url": self.source_url,
            "held_days": self.held_days,
            "situation": self.situation(0),
            "trial": self.trial_summary(),
        })
    }

    /// All tests added up, so a rerun can't replace a result you didn't like. Needs `trials` loaded.
    pub fn trial_summary(&self) -> Option<Value> {
        let last = self.trials.iter().max_by_key(|trial| trial.id)?;
        let sum = |field: fn(&Trial) -> i64| self.trials.iter().map(field).sum::<i64>();

        Some(json!({
            "tries": sum(|t| t.tries),
            "vague_hits": sum(|t| t.vague_hits),
            "word_hits": sum(|t| t.word_hits),
            "plain_hits": sum(|t| t.plain_hits),
            "model": last.model,
            "vague_reply": last.vague_reply,
            "word_reply": last.word_reply,
            "plain_reply": last.plain_reply,
        }))
    }

    /// What to look for in real prompts. Loose one-word forms are left out: "seam" could mean anything.
    pub fn phrases(&self) -> Vec<String> {
        if self.common {
            return Vec::new();
        }
        let stem: String = self.term.to_lowercase().chars().take(6).collect();
        let one_word = !self.term.contains(char::is_whitespace);
        let telling = |form: &&String| {
            form.contains(|c: char| c.is_whitespace() || c == '-')
                || (one_word && form.to_lowercase().starts_with(&stem))
        };

        std::iter::once(&self.term)
            .chain(self.accepted().iter().filter(telling))
            .cloned()
            .collect()
    }
}

/// Trims, and turns every run of whitespace into one space.
pub fn squish(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn address<S: serde::Serializer>(image: &Option<String>, serializer: S) -> Result<S::Ok, S::Error> {
    serde::Serialize::serialize(&image.as_deref().map(images::address), serializer)
}

fn list(column: &Option<Json<Vec<String>>>) -> &[String] {
    column.as_ref().map_or(&[], |list| list.as_slice())
}
