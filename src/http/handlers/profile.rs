use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct Profile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewPassword {
    #[validate(required, current_password)]
    #[allow(dead_code)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[validate(required, current_password)]
    #[allow(dead_code)]
    password: Password,
}

pub async fn edit() -> Page {
    inertia::render("settings/profile", props! { mustVerifyEmail => false })
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<Profile>,
) -> laravel::Result<Redirect> {
    let new_email = user.email != form.email;
    let mut update = user.update().name(form.name).email(form.email);
    if new_email {
        update = update.email_verified_at(None::<Timestamp>);
    }
    update.await?;

    Ok(redirect!(edit))
}

pub async fn destroy(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    _form: Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    auth.logout().await?;
    user.delete().await?;

    Ok(Redirect::to("/"))
}

pub async fn edit_password() -> Page {
    inertia::render("settings/password", props! { mustVerifyEmail => false })
}

pub async fn update_password(auth: Auth<User>, Valid(form): Valid<NewPassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    Ok(Redirect::back())
}
