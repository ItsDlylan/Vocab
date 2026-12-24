use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{account, answers, connections, library, profile, today, topics};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/today");

    route.middleware(Authenticate).group(|route| {
        route.get("/today", today::show);
        route.get("/progress", today::progress);
        route.post("/terms/{term}/answer", answers::answer);
        route.post("/terms/{term}/learn", answers::learn);
        route.post("/terms/{term}/practice", answers::practice);
        route.post("/terms/{term}/used", today::mark_used);

        route.get("/library", library::index);
        route.get("/topics/new", topics::new);
        route.post("/topics/shape", topics::shape);
        route.post("/topics", topics::store);
        route.patch("/topics", topics::update);
        route.delete("/topics/{topic}", topics::destroy);
        route.get("/inbox", library::inbox);
        route.post("/inbox", library::import);
        route.post("/inbox/ask", library::ask);
        route.patch("/terms", library::set_status);
        route.delete("/terms/{term}", library::destroy);

        route.redirect("/settings", "/settings/profile");
        route.get("/settings/profile", profile::edit);
        route.patch("/settings/profile", profile::update);
        route.delete("/settings/profile", profile::destroy);
        route.get("/settings/password", profile::edit_password);
        route.put("/settings/password", profile::update_password);
        route.inertia("/settings/appearance", "settings/appearance");
        route.get("/settings/connections", connections::index);
        route.post("/settings/connections", connections::store);
        route.put("/settings/connections/webhook", connections::save_webhook);
        route.delete("/settings/connections/webhook", connections::remove_webhook);
        route.delete("/settings/connections/{key}", connections::destroy);

        route.get("/verify-email", account::verification_notice);
        route
            .get("/verify-email/{id}/{hash}", account::verify_email)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
        route
            .post("/email/verification-notification", account::resend_verification)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route.get("/confirm-password", account::show_confirm_password);
        route.post("/confirm-password", account::confirm_password);
        route.post("/logout", account::logout);
    });

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", account::show_register);
        route.post("/register", account::register);
        route.get("/login", account::show_login);
        route.post("/login", account::login);
        route.get("/forgot-password", account::show_forgot_password);
        route.post("/forgot-password", account::send_reset_link);
        route.get("/reset-password/{token}", account::show_reset_password);
        route.post("/reset-password", account::reset_password);
    });
}
