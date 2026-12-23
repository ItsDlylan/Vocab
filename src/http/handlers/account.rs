//! Signing up, signing in, and proving who you are.

use laravel::auth::{Auth, EmailVerification, MustVerifyEmail, Passwords};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::validation::invalid;

use super::today;
use crate::models::User;
use crate::services::term_inbox;

#[laravel::input]
#[validate(anyone)]
pub struct SignUp {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn show_register() -> laravel::Result<Response> {
    if User::query().exists().await? {
        return Ok(redirect!(show_login).into_response());
    }

    Ok(inertia::render("auth/register", ()).into_response())
}

pub async fn register(auth: Auth<User>, Valid(form): Valid<SignUp>) -> laravel::Result<Redirect> {
    // One person's app: once an account exists, sign-up is closed.
    if User::query().exists().await? {
        laravel::abort!(403, "Sign-up is closed.");
    }

    let user = create!(User {
        name: form.name,
        email: form.email,
        password: &form.password
    })
    .await?;
    term_inbox::add_starter_deck(&user).await?;
    auth.login(&user).await?;

    Ok(redirect!(today::show))
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("auth/login", props! { canResetPassword => true })
}

pub async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password)
        .remember(form.remember)
        .throttle(Limit::per_minute(5))
        .await?;

    Ok(Redirect::intended(today::show, ()))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/"))
}

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

pub async fn show_forgot_password() -> Page {
    inertia::render("auth/forgot-password", ())
}

pub async fn send_reset_link(
    passwords: Passwords<User>,
    Valid(form): Valid<ForgotPassword>,
) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Redirect::back().with("status", "A reset link will be sent if the account exists."))
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::auth::page(reset_password)]
pub async fn show_reset_password(Params(token): Params<String>, Query(ResetLink { email }): Query<ResetLink>) -> Page {
    inertia::render("auth/reset-password", props! { token, email })
}

pub async fn reset_password(
    passwords: Passwords<User>,
    Valid(form): Valid<ResetPassword>,
) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(redirect!(show_login).with("status", "Your password has been reset."))
}

#[laravel::auth::page(verification_notice)]
pub async fn verification_notice(user: Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::intended(today::show, ()).into_response();
    }

    inertia::render("auth/verify-email", ()).into_response()
}

pub async fn resend_verification(
    user: Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::intended(today::show, ()));
    }
    verification.send_link(&user).await?;

    Ok(Redirect::back().with("status", "verification-link-sent"))
}

#[laravel::auth::page(verify_email)]
pub async fn verify_email(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    verification.verify().await?;

    Ok(Redirect::intended(today::show, ()).with_query([("verified", 1)]))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required)]
    password: Password,
}

pub async fn show_confirm_password() -> Page {
    inertia::render("auth/confirm-password", ())
}

pub async fn confirm_password(
    auth: Auth<User>,
    user: Authenticated<User>,
    Valid(form): Valid<ConfirmPassword>,
) -> laravel::Result<Redirect> {
    if auth.validate(&user.email, &form.password).await?.is_none() {
        invalid!(password => "The provided password is incorrect.");
    }

    Ok(Redirect::intended(today::show, ()))
}
