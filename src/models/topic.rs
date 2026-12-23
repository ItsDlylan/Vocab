use laravel::model::model;
use laravel::time::Timestamp;

/// A topic the owner made or described. Its name is what words are generated for.
/// Terms hold the name too, so a topic that only came with words has no row here.
#[model]
pub struct Topic {
    pub id: i64,
    #[serde(skip)]
    pub user_id: i64,
    pub name: String,
    #[serde(skip)]
    pub key: String,
    /// What knowing the words lets the owner ask for.
    pub goal: Option<String>,
    /// What belongs in the topic, and what doesn't.
    pub covers: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
