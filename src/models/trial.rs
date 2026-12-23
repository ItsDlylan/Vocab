use laravel::model::model;
use laravel::time::Timestamp;

/// One test on Claude: a vague request alone, with the word added, and with a plain description added.
#[model]
pub struct Trial {
    pub id: i64,
    pub term_id: i64,
    pub model: String,
    pub tries: i64,
    pub vague_hits: i64,
    pub word_hits: i64,
    pub plain_hits: i64,
    pub vague_reply: String,
    pub word_reply: String,
    pub plain_reply: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
