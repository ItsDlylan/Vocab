use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::guards::ApiKeys;
use crate::http::handlers::{answers, menubar};
use crate::http::middleware::menubar_keys_only;

/// What the menu bar app talks to.
pub fn routes(route: &mut Router) {
    route
        .middleware(Authenticate::via::<ApiKeys>())
        .middleware(menubar_keys_only)
        .middleware(Throttle::per_minute(120).bucket("api"))
        .group(|route| {
            route.get("/study", menubar::study);
            route.post("/ask", menubar::ask);
            route.get("/words", menubar::words);
            route.post("/uses", menubar::detected);
            route.get("/candidates", menubar::candidates);
            route.post("/terms/{term}/answer", answers::answer);
            route.post("/terms/{term}/learn", answers::learn);
            route.post("/terms/{term}/practice", answers::practice);
            route.post("/terms/{term}/steer", menubar::steered);
            route.post("/terms/{term}/used", menubar::mark_used);
            route.post("/terms/{term}/suggestions", menubar::suggest);
            route.post("/terms/{term}/trial", menubar::trial);
        });
}
