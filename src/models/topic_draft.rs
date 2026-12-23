use laravel::db::Json;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::Serialize;

use super::word_request::late_before;

/// A rough idea that the Grok bot was asked to turn into topics.
#[model]
pub struct TopicDraft {
    pub id: i64,
    pub user_id: i64,
    pub idea: String,
    pub options: Option<Json<Vec<TopicOption>>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// One topic that the bot proposes.
#[laravel::input]
#[derive(Clone, Debug, Serialize)]
pub struct TopicOption {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, max_length(500))]
    pub goal: String,
    #[validate(required, max_length(1000))]
    pub covers: String,
    /// Words it would teach, to judge it by.
    #[validate(required, max_items(5), each(max_length(120)))]
    pub examples: Vec<String>,
}

impl TopicDraft {
    pub fn state(&self) -> &'static str {
        if self.options.is_some() {
            "answered"
        } else if self.created_at <= late_before() {
            "late"
        } else {
            "waiting"
        }
    }
}
