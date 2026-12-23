use laravel::model::model;
use laravel::time::Timestamp;

/// One answer to a card. Never changed afterwards, so it can show what is sticking.
#[model]
pub struct Review {
    pub id: i64,
    pub term_id: i64,
    pub cue: String,
    pub answer: Option<String>,
    pub result: String,
    pub level: Option<i64>,
    pub gap_minutes: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Review {
    pub const CORRECT: &str = "correct";
    pub const HINTED: &str = "hinted";
    pub const ALTERNATIVE: &str = "alternative";
    pub const MISS: &str = "miss";
}
