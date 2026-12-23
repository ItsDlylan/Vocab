mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

use super::guards::Ability;
use crate::models::ApiKey;

pub use handle_inertia_requests::HandleInertiaRequests;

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
