use laravel::db::Condition;
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;

const PATIENCE_MINUTES: i64 = 15;

/// A list you asked the Grok bot for.
#[model]
pub struct WordRequest {
    pub id: i64,
    pub user_id: i64,
    pub topic: Option<String>,
    pub count: i64,
    pub added: Option<i64>,
    pub answered_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl WordRequest {
    pub fn is_waiting() -> Condition {
        Self::answered_at.is_null() & Self::created_at.gt(late_before())
    }

    pub fn state(&self) -> &'static str {
        if self.answered_at.is_some() {
            "answered"
        } else if self.created_at <= late_before() {
            "late"
        } else {
            "waiting"
        }
    }
}

/// The bot has not answered a request made before this in time.
pub(super) fn late_before() -> Timestamp {
    laravel::now().timestamp().minus(PATIENCE_MINUTES.minutes())
}
