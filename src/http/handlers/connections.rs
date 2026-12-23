//! Keys for the Grok bot, Claude and the menu bar app.

use std::sync::LazyLock;

use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::url;
use regex::Regex;
use serde_json::{Value, json};

use crate::models::{ApiKey, User};

/// People may paste the ready-made header instead of the bare key.
static HEADER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(Authorization:\s*)?Bearer\s+").expect("a valid pattern"));

#[laravel::input]
#[validate(authenticated)]
pub struct NewKey {
    #[validate(required, one_of(["grok", "claude", "menubar"]))]
    kind: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Webhook {
    #[validate(required, url("https"), max_length(2048))]
    url: String,
    #[validate(required, max_length(1000))]
    key: String,
}

pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    Ok(inertia::render(
        "settings/connections",
        props! {
            keys => user.api_keys().order_by(ApiKey::id.desc()).get().await?,
            newKey => session.get::<Value>("newKey"),
            mcpUrl => url::to("/mcp"),
            appUrl => url::to("/"),
            webhookConnected => user.grok_webhook_url.is_some(),
        },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewKey>) -> laravel::Result<Redirect> {
    let (name, ability) = match form.kind.as_str() {
        "menubar" => ("Menu bar app", ApiKey::MENUBAR),
        // Claude uses the same three tools as Grok.
        "claude" => ("Claude", ApiKey::GROK),
        _ => ("Grok bot", ApiKey::GROK),
    };
    let value = ApiKey::issue(&user, name, ability).await?;

    // Shown once; only a hash is stored.
    Ok(redirect!(index).with("newKey", json!({ "kind": form.kind, "value": value })))
}

/// Where to reach the Grok routine that writes new words. Never sent back to the browser.
pub async fn save_webhook(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<Webhook>,
) -> laravel::Result<Redirect> {
    let key = HEADER.replace(&form.key, "").into_owned();
    update!(user {
        grok_webhook_url: form.url,
        grok_webhook_key: key
    })
    .await?;

    Ok(redirect!(index))
}

pub async fn remove_webhook(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    update!(user {
        grok_webhook_url: None::<String>,
        grok_webhook_key: None::<String>
    })
    .await?;

    Ok(redirect!(index))
}

pub async fn destroy(user: Authenticated<User>, Params(key): Params<i64>) -> laravel::Result<Redirect> {
    user.api_keys().filter(ApiKey::id.eq(key)).delete().await?;

    Ok(redirect!(index))
}
