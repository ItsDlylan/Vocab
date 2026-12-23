mod common;

use app::models::{Term, User, WordRequest};
use app::services::grok_bot;
use common::{grok_key, menubar_key, tool};
use laravel::db;
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::Value;

const URL: &str = "https://grok.example/hook";

fn easing(extra: Value) -> Value {
    let mut list = json!({ "topic": "T", "terms": [{ "term": "Easing", "definition": "d", "prompt": "p", "situations": ["a", "b"] }] });
    list.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    list
}

async fn connect(app: &Application, user: &User) {
    app.put("/settings/connections/webhook")
        .acting_as(user)
        .form([("url", URL), ("key", "Authorization: Bearer s3cret")])
        .await
        .assert_redirect_to("/settings/connections")
        .assert_valid(&["url", "key"]);
}

async fn state(user: &User) -> laravel::Result<Value> {
    Ok(grok_bot::status(&User::find_or_fail(user.id).await?).await?["last"]["state"].clone())
}

#[laravel::test]
async fn the_webhook_is_encrypted_and_never_shown(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    connect(&app, &user).await;

    let stored = db::query!("SELECT grok_webhook_key FROM users")
        .scalar::<String>()
        .await?
        .unwrap();
    assert!(!stored.contains("s3cret"));
    assert_eq!(
        User::find_or_fail(user.id).await?.grok_webhook_key.unwrap().as_str(),
        "s3cret"
    );
    let page = app
        .get("/settings/connections")
        .acting_as(&User::find_or_fail(user.id).await?)
        .await;
    page.assert_ok()
        .assert_dont_see("s3cret")
        .assert_dont_see("grok.example");
    page.assert_inertia().equals("webhookConnected", true);

    app.put("/settings/connections/webhook")
        .acting_as(&user)
        .form([("url", "http://grok.example"), ("key", "k")])
        .await
        .assert_invalid(&["url"]);
    app.delete("/settings/connections/webhook")
        .acting_as(&User::find_or_fail(user.id).await?)
        .await
        .assert_redirect();
    assert!(User::find_or_fail(user.id).await?.grok_webhook_key.is_none());

    Ok(())
}

#[laravel::test]
async fn asking_starts_the_routine_and_the_answer_closes_the_request(app: Application) -> laravel::Result<()> {
    let http = client::fake().with(URL, 200);
    let user = User::factory().create().await?;
    connect(&app, &user).await;
    let user = User::find_or_fail(user.id).await?;
    let ask = |topic, count| {
        app.post("/inbox/ask")
            .acting_as(&user)
            .form([("topic", topic), ("count", count)])
    };

    ask("Animation", "10").await.assert_valid(&["topic", "count", "grok"]);
    let request = user.word_requests().first_or_fail().await?;
    http.assert_sent(|sent| {
        sent.has_header("authorization", "Bearer s3cret")
            && sent.data()["topic"] == "Animation"
            && sent.data()["count"] == 10
            && sent.data()["request_id"] == request.id
    });
    assert_eq!(state(&user).await?, "waiting");

    ask("", "5").await.assert_invalid(&["grok"]); // One at a time.

    let (failed, _) = tool(
        &app,
        &grok_key(&user).await?,
        "add-terms",
        easing(json!({ "request_id": request.id })),
    )
    .await;
    assert!(!failed);
    assert_eq!(state(&user).await?, "answered");
    assert_eq!(WordRequest::find_or_fail(request.id).await?.added, Some(1));

    Ok(())
}

#[laravel::test]
async fn a_daily_list_leaves_the_waiting_request_open(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(URL, 200);
    let user = User::factory().create().await?;
    connect(&app, &user).await;
    let user = User::find_or_fail(user.id).await?;
    app.post("/inbox/ask").acting_as(&user).form([("count", "5")]).await;

    let (failed, _) = tool(&app, &grok_key(&user).await?, "add-terms", easing(json!({}))).await;
    assert!(!failed);
    assert_eq!(Term::query().count().await?, 1);
    assert_eq!(state(&user).await?, "waiting");

    Ok(())
}

#[laravel::test]
async fn a_silent_bot_can_be_asked_again(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(URL, 200);
    let user = User::factory().create().await?;
    connect(&app, &user).await;
    let user = User::find_or_fail(user.id).await?;
    app.post("/inbox/ask").acting_as(&user).form([("count", "5")]).await;
    app.travel(16.minutes());

    assert_eq!(state(&user).await?, "late");
    app.post("/inbox/ask")
        .acting_as(&user)
        .form([("count", "5")])
        .await
        .assert_valid(&["grok"]);
    assert_eq!(user.word_requests().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn a_refusal_is_explained_and_leaves_nothing_waiting(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let ask = async |user: &User| app.post("/inbox/ask").acting_as(user).form([("count", "5")]).await;
    ask(&user)
        .await
        .assert_invalid_messages(&[("grok", "Connect the Grok webhook in Settings first.")]);
    connect(&app, &user).await;
    let user = User::find_or_fail(user.id).await?;

    let _http = client::fake().with(
        URL,
        client::sequence()
            .push(401)
            .push(302)
            .push(429)
            .push(client::failed_connection()),
    );
    for reason in ["key", "error 302", "hourly limit", "Couldn't reach"] {
        ask(&user).await.assert_invalid_messages(&[("grok", reason)]);
    }
    assert_eq!(state(&user).await?, Value::Null);

    Ok(())
}

#[laravel::test]
async fn the_menu_bar_app_can_ask_too(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(URL, 200);
    let user = User::factory().create().await?;
    connect(&app, &user).await;
    let key = menubar_key(&user).await?;
    let ask = |body: Value| app.post("/api/ask").token(&key).json(body);

    ask(json!({ "topic": "", "count": 10 }))
        .await
        .assert_ok()
        .assert_json_path("grok.last.state", "waiting");
    ask(json!({ "count": 10 }))
        .await
        .assert_unprocessable()
        .assert_json_path("message", "Grok is still working on your last request.");

    Ok(())
}
