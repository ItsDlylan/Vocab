use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Term, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let owner = user.clone();

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => json!({ "user": user }),
            status => request.session()?.get::<String>("status"),
            canRegister => inertia::lazy(async || Ok::<_, laravel::Error>(!User::query().exists().await?)),
            inboxCount => inertia::lazy(async move || match &owner {
                Some(user) => user.terms().filter(Term::status.eq(Term::INBOX)).count().await,
                None => Ok(0),
            }),
        })
    }
}
