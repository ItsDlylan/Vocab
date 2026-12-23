use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::guards::ApiKeys;
use crate::http::handlers::mcp;
use crate::http::middleware::grok_keys_only;

/// What the Grok bot and Claude talk to.
pub fn routes(route: &mut Router) {
    route
        .post("/mcp", mcp::handle)
        .middleware(Authenticate::via::<ApiKeys>())
        .middleware(grok_keys_only)
        .middleware(Throttle::per_minute(120).bucket("api"));
}
