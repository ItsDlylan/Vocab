use laravel::model::{create, model};
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use super::User;

/// A key for the Grok bot, Claude or the menu bar app. Only a hash is stored.
#[model]
pub struct ApiKey {
    pub id: i64,
    #[serde(skip)]
    pub user_id: i64,
    pub name: String,
    #[serde(skip)]
    pub ability: String,
    #[serde(skip)]
    pub hash: String,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ApiKey {
    pub const GROK: &str = "grok";
    pub const MENUBAR: &str = "menubar";

    /// Returns the key's text, which can't be read again later.
    pub async fn issue(user: &User, name: &str, ability: &str) -> laravel::Result<String> {
        let secret = laravel::str::random(48);
        let key = create!(ApiKey {
            user_id: user.id,
            name,
            ability,
            hash: Self::digest(&secret)
        })
        .await?;

        Ok(format!("{}|{secret}", key.id))
    }

    pub async fn matching(text: &str) -> laravel::Result<Option<Self>> {
        let secret = text.split_once('|').map_or(text, |(_, secret)| secret);

        Self::first_where(Self::hash.eq(Self::digest(secret))).await
    }

    fn digest(secret: &str) -> String {
        hex::encode(Sha256::digest(secret))
    }
}
