mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

use super::guards::Ability;
use crate::config::vocab::vocab;
use crate::models::ApiKey;
use crate::services::snapshot;

pub use handle_inertia_requests::HandleInertiaRequests;

/// Saves the database after every request that may have changed it.
#[middleware]
pub async fn keep_snapshot(request: Request, next: Next) -> laravel::Result<Response> {
    let changes = !matches!(request.method().as_str(), "GET" | "HEAD" | "OPTIONS");
    if !vocab().snapshot || !(changes || snapshot::is_behind()) {
        return Ok(next.run(request).await);
    }

    // One change at a time, so none can land between the check for newer data and the save.
    let _turn = snapshot::turn().await;
    snapshot::catch_up().await?;
    let response = next.run(request).await;
    snapshot::save().await?;

    Ok(response)
}

/// Each key can only do its own job.
#[middleware]
pub async fn menubar_keys_only(request: Request, next: Next) -> laravel::Result<Response> {
    require(&request, ApiKey::MENUBAR)?;

    Ok(next.run(request).await)
}

/// Claude's keys count as Grok's, because both use the same three tools.
#[middleware]
pub async fn grok_keys_only(request: Request, next: Next) -> laravel::Result<Response> {
    require(&request, ApiKey::GROK)?;

    Ok(next.run(request).await)
}

fn require(request: &Request, ability: &str) -> laravel::Result<()> {
    if request.extension::<Ability>().is_none_or(|held| held.0 != ability) {
        laravel::abort!(403, "This key is for something else.");
    }

    Ok(())
}
