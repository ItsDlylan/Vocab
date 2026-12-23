use laravel::auth::Authenticate;
use laravel::http::middleware::{LimitBody, Throttle, ValidateSignature};
use laravel::prelude::*;

use crate::http::guards::ApiKeys;
use crate::http::handlers::{images, mcp};
use crate::http::middleware::grok_keys_only;

/// What the Grok bot and Claude talk to.
pub fn routes(route: &mut Router) {
    route
        .post("/mcp", mcp::handle)
        .middleware(Authenticate::via::<ApiKeys>())
        .middleware(grok_keys_only)
        .middleware(Throttle::per_minute(120).bucket("api"));

    // The bot gets this link from the add-image tool, so its key never has to leave the connector.
    route
        .put("/images/upload/{term}", images::store)
        .middleware(ValidateSignature)
        .middleware(LimitBody::bytes(images::MAX_BYTES))
        .middleware(Throttle::per_minute(60).bucket("images"));
    route.get("/images/{name}", images::show);
}
