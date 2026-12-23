use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{ApiKey, User};

/// Finds the owner of the key in the `Authorization: Bearer` header.
#[singleton]
pub struct ApiKeys;

/// What the request's key may do.
#[derive(Clone)]
pub struct Ability(pub String);

impl RequestGuard for ApiKeys {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        let found = match request.bearer_token() {
            Some(text) => ApiKey::matching(text).await?,
            None => None,
        };
        let Some(mut key) = found else {
            return Err(laravel::abort(401).with_header("WWW-Authenticate", "Bearer"));
        };

        update!(key {
            last_used_at: laravel::now()
        })
        .await?;
        request.extensions_mut().insert(Ability(key.ability));

        User::find(key.user_id).await
    }
}
