//! Answering cards, for both the web app and the menu bar app.

use laravel::prelude::*;
use serde_json::{Value, json};

use super::own;
use crate::models::{Term, User};
use crate::services::study;

#[laravel::input]
#[validate(authenticated)]
pub struct Answer {
    #[validate(max_length(500))]
    answer: Option<String>,
    #[serde(default)]
    hinted: bool,
    #[validate(between(0, 2))]
    hints: Option<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Practice {
    #[validate(required, max_length(5000))]
    body: String,
}

pub async fn answer(user: Authenticated<User>, term: Term, Valid(form): Valid<Answer>) -> laravel::Result<Json<Value>> {
    own(&user, &term)?;

    Ok(Json(
        study::answer(&term, form.answer.as_deref(), form.hinted, form.hints).await?,
    ))
}

pub async fn learn(user: Authenticated<User>, term: Term) -> laravel::Result<Json<Value>> {
    own(&user, &term)?;
    study::learn(&term).await?;

    Ok(Json(json!({ "saved": true })))
}

pub async fn practice(
    user: Authenticated<User>,
    term: Term,
    Valid(form): Valid<Practice>,
) -> laravel::Result<Json<Value>> {
    own(&user, &term)?;
    study::practice(&term, &form.body).await?;

    Ok(Json(json!({ "saved": true })))
}
