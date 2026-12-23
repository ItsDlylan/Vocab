use app::models::{Term, User};
use laravel::auth::events::EmailVerified;
use laravel::auth::{ResetPasswordEmail, VerificationEmail};
use laravel::hash;
use laravel::testing::prelude::*;
use laravel::{event, mail};

const DETAILS: [(&str, &str); 4] = [
    ("name", "A"),
    ("email", "a@example.com"),
    ("password", "password"),
    ("password_confirmation", "password"),
];

#[laravel::test]
async fn the_login_screen_can_be_rendered(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/login");
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/today")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_cannot_log_in_with_a_wrong_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_verification_screen_can_be_rendered(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/verify-email");

    Ok(())
}

#[laravel::test]
async fn an_email_can_be_verified(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let events = event::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_session_has("status", "verification-link-sent");
    let link = mail.queued::<VerificationEmail>()[0].mailable().url.clone();
    app.get(&link)
        .acting_as(&user)
        .await
        .assert_redirect_to("/today?verified=1");

    events.assert_dispatched::<EmailVerified<User>>();
    assert!(User::find_or_fail(user.id).await?.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn an_email_is_not_verified_with_a_changed_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/email/verification-notification").acting_as(&user).await;
    let link = mail.queued::<VerificationEmail>()[0].mailable().url.clone();
    let (path, query) = link.split_once('?').unwrap();
    let changed = format!("{}0?{query}", &path[..path.len() - 1]);
    app.get(&changed).acting_as(&user).await.assert_forbidden();

    assert!(User::find_or_fail(user.id).await?.email_verified_at.is_none());

    Ok(())
}

#[laravel::test]
async fn the_confirm_password_screen_can_be_rendered(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/confirm-password").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_password_can_be_confirmed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let confirm = |password| {
        app.post("/confirm-password")
            .acting_as(&user)
            .form([("password", password)])
    };

    confirm("password").await.assert_redirect().assert_valid(&["password"]);
    confirm("wrong-password").await.assert_invalid(&["password"]);

    Ok(())
}

#[laravel::test]
async fn a_forgotten_password_can_be_reset(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.get("/forgot-password").await.assert_ok();
    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();
    let token = mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone();

    app.get(format!("/reset-password/{token}?email={}", user.email))
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/reset-password")
        .equals("token", &token)
        .equals("email", &user.email);
    let form = [
        ("token", token.as_str()),
        ("email", user.email.as_str()),
        ("password", "new-password"),
        ("password_confirmation", "new-password"),
    ];
    app.post("/reset-password")
        .form(form)
        .await
        .assert_redirect_to("/login")
        .assert_valid(&["email", "password"]);
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);
    app.post("/reset-password").form(form).await.assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn the_first_account_gets_the_starter_deck_and_closes_sign_up(app: Application) -> laravel::Result<()> {
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/register")
        .equals("canRegister", true);
    app.post("/register")
        .form(DETAILS)
        .await
        .assert_redirect_to("/today")
        .assert_authenticated();
    let user = User::query().first_or_fail().await?;
    assert_eq!(user.terms().filter(Term::is_active()).count().await?, 42);

    app.get("/register").await.assert_redirect_to("/login");
    let mut second = DETAILS;
    second[1].1 = "b@example.com";
    app.post("/register").form(second).await.assert_forbidden();
    assert_eq!(User::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_password_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let update = |current| {
        app.put("/settings/password")
            .from("/settings/password")
            .acting_as(&user)
            .form([
                ("current_password", current),
                ("password", "new-password"),
                ("password_confirmation", "new-password"),
            ])
    };

    update("wrong-password")
        .await
        .assert_redirect_back_with_errors(&["current_password"]);
    update("password").await.assert_redirect_back_without_errors();
    assert!(hash::check("new-password", &User::find_or_fail(user.id).await?.password).await);

    Ok(())
}

#[laravel::test]
async fn profile_information_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/settings/profile").acting_as(&user).await.assert_ok();

    let save = |email: String| {
        app.patch("/settings/profile")
            .acting_as(&user)
            .form([("name", "Test User".to_owned()), ("email", email)])
    };
    save(user.email.clone())
        .await
        .assert_redirect_to("/settings/profile")
        .assert_valid(&["email"]);
    let saved = User::find_or_fail(user.id).await?;
    assert_eq!(saved.name, "Test User");
    assert!(saved.email_verified_at.is_some());

    save("test@example.com".to_owned())
        .await
        .assert_redirect_to("/settings/profile");
    let saved = User::find_or_fail(user.id).await?;
    assert_eq!(saved.email, "test@example.com");
    assert!(saved.email_verified_at.is_none());

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_account_with_the_right_password(app: Application) -> laravel::Result<()> {
    let user = common::owner().await?;
    let delete = |password| {
        app.delete("/settings/profile")
            .from("/settings/profile")
            .acting_as(&user)
            .form([("password", password)])
    };

    delete("wrong-password").await.assert_invalid(&["password"]);
    app.assert_model_exists(&user).await;
    delete("password").await.assert_redirect_to("/").assert_guest();
    app.assert_model_missing(&user).await;
    app.assert_database_empty("terms").await;

    Ok(())
}

mod common;
