use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct TermUse {
    pub id: i64,
    pub term_id: i64,
    pub kind: String,
    #[default]
    pub source: String,
    #[default]
    pub unprompted: bool,
    pub body: Option<String>,
    pub outcome: Option<serde_json::Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl TermUse {
    pub const PRACTICE: &str = "practice";
    pub const STEER: &str = "steer";
    pub const REAL: &str = "real";

    pub const DETECTED: &str = "detected";
    pub const REPORTED: &str = "reported";
}
