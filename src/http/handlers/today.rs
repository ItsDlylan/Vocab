use laravel::inertia::{self, Page};
use laravel::prelude::*;

use super::own;
use crate::models::{Term, User};
use crate::services::{progress as progress_report, study};

#[laravel::query]
pub struct Extra {
    /// Browsers send `extra=1`.
    #[default]
    extra: String,
}

impl Extra {
    pub fn wanted(&self) -> bool {
        matches!(self.extra.as_str(), "1" | "true" | "on" | "yes")
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct Used {
    #[validate(max_length(5000))]
    pub body: Option<String>,
}

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>, Query(extra): Query<Extra>) -> laravel::Result<Page> {
    Ok(inertia::render("today", study::snapshot(&user, extra.wanted()).await?))
}

pub async fn progress(user: Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render("progress", progress_report::of(&user).await?))
}

pub async fn mark_used(user: Authenticated<User>, term: Term, Valid(form): Valid<Used>) -> laravel::Result<Redirect> {
    own(&user, &term)?;
    study::report_use(&term, form.body.as_deref()).await?;

    Ok(Redirect::back())
}
