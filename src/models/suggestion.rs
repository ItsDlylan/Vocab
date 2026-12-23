use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use super::Term;

/// A place in one of the owner's projects where Claude found a use for a term.
#[model]
pub struct Suggestion {
    pub id: i64,
    pub term_id: i64,
    pub origin: String,
    pub project: String,
    pub place: String,
    pub why: String,
    pub prompt: String,
    pub used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub term: BelongsTo<Term>,
}

impl Suggestion {
    pub const DAILY: &str = "daily";
    pub const ASKED: &str = "asked";
}
