mod common;

use app::models::{Suggestion, Term, TermUse, User};
use app::services::study;
use common::{fresh, grok_key, menubar_key, owner, word};
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::Value;

fn found() -> Value {
    json!({ "origin": "daily", "project": "Shop", "place": "a.php, pay()", "why": "It charges twice.", "prompt": "Make pay() idempotent." })
}

fn with(mut base: Value, changes: Value) -> Value {
    base.as_object_mut()
        .unwrap()
        .extend(changes.as_object().unwrap().clone());
    base
}

/// An owner who is caught up, so finds may show, with one active word and a key.
async fn caught_up() -> laravel::Result<(User, Term, String)> {
    let user = owner().await?;
    let mut term = word(&user, "Idempotent").await?;
    update!(user.terms().filter(Term::id.ne(term.id)) { status: Term::SKIPPED }).await?;
    update!(term {
        level: 0,
        due_at: laravel::now().plus(1.month())
    })
    .await?;
    let key = menubar_key(&user).await?;

    Ok((user, term, key))
}

#[laravel::test]
async fn only_studied_words_are_candidates_and_a_found_one_rests(app: Application) -> laravel::Result<()> {
    let (_, mut term, key) = caught_up().await?;
    let candidates = || app.get("/api/candidates").token(&key);
    candidates().await.assert_ok().assert_json_count_at("candidates", 0);

    update!(term { due_at: laravel::now() }).await?;
    study::answer(&term, Some("idempotent"), false, None).await?;
    candidates()
        .await
        .assert_json_count_at("candidates", 1)
        .assert_json_path("candidates.0.term", "Idempotent");

    app.post(format!("/api/terms/{}/suggestions", term.id))
        .token(&key)
        .json(found())
        .await
        .assert_ok();
    candidates().await.assert_json_count_at("candidates", 0);
    app.travel(15.days());
    candidates().await.assert_json_count_at("candidates", 1);

    Ok(())
}

#[laravel::test]
async fn a_daily_find_shows_until_its_prompt_is_used(app: Application) -> laravel::Result<()> {
    let (_, term, key) = caught_up().await?;
    let post = |path: &str, body: Value| {
        app.post(format!("/api/terms/{}/{path}", term.id))
            .token(&key)
            .json(body)
    };

    post("suggestions", found())
        .await
        .assert_json_path("suggestion.term", "Idempotent")
        .assert_json_path("suggestion.project", "Shop");
    post("used", json!({ "body": "Another prompt" }))
        .await
        .assert_json_path("suggestion.place", "a.php, pay()");
    post("used", json!({ "body": found()["prompt"] }))
        .await
        .assert_json_path("suggestion", json!(null))
        .assert_json_path("used_days", 1);
    assert!(term.suggestions().first_or_fail().await?.used_at.is_some());

    Ok(())
}

#[laravel::test]
async fn a_daily_find_leaves_the_study_screen_after_a_day_but_stays_in_the_library(
    app: Application,
) -> laravel::Result<()> {
    let (user, term, key) = caught_up().await?;
    app.post(format!("/api/terms/{}/suggestions", term.id))
        .token(&key)
        .json(found())
        .await
        .assert_ok();
    app.travel(25.hours());
    app.get("/api/study")
        .token(&key)
        .await
        .assert_json_path("suggestion", json!(null));

    app.get("/library")
        .acting_as(&user)
        .await
        .assert_inertia()
        .satisfies("terms", |terms: Vec<Value>| {
            terms
                .iter()
                .any(|t| t["term"] == "Idempotent" && t["suggestions"][0]["project"] == "Shop")
        });

    Ok(())
}

#[laravel::test]
async fn an_asked_for_find_is_kept_without_taking_over_the_study_screen(app: Application) -> laravel::Result<()> {
    let (_, term, key) = caught_up().await?;
    app.post(format!("/api/terms/{}/suggestions", term.id))
        .token(&key)
        .json(with(found(), json!({ "origin": "asked" })))
        .await
        .assert_ok()
        .assert_json_path("suggestion", json!(null));
    assert_eq!(Suggestion::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn other_peoples_terms_and_grok_keys_are_refused(app: Application) -> laravel::Result<()> {
    let (user, term, _) = caught_up().await?;
    let stranger = menubar_key(&User::factory().create().await?).await?;
    app.post(format!("/api/terms/{}/suggestions", term.id))
        .token(&stranger)
        .json(found())
        .await
        .assert_forbidden();
    app.get("/api/candidates")
        .token(&grok_key(&user).await?)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_hook_reports_words_and_times_only(app: Application) -> laravel::Result<()> {
    let (_, term, key) = caught_up().await?;
    let words = app.get("/api/words").token(&key).await.assert_ok().json()["words"].clone();
    assert_eq!(
        words[0].as_object().unwrap().keys().collect::<Vec<_>>(),
        ["id", "term", "definition", "phrases"]
    );

    let now = laravel::now().timestamp().as_second();
    let use_ = json!({ "term_id": term.id, "at": now, "prompted": false });
    let report = |uses: Value| app.post("/api/uses").token(&key).json(json!({ "uses": uses }));
    let unknown = with(use_.clone(), json!({ "term_id": 999999 }));
    report(json!([use_, use_, unknown]))
        .await
        .assert_ok()
        .assert_json_path("recorded", 1);
    report(json!([use_])).await.assert_json_path("recorded", 0); // Resent after a lost reply.
    report(json!([])).await.assert_json_path("recorded", 0);
    report(json!([with(use_.clone(), json!({ "at": now + 900 }))]))
        .await
        .assert_unprocessable();
    assert_eq!(term.uses().first_or_fail().await?.body, None);

    Ok(())
}

#[laravel::test]
async fn tests_on_claude_add_up_and_a_round_is_kept(app: Application) -> laravel::Result<()> {
    let (_, term, key) = caught_up().await?;
    let post = |path: &str, body: Value| {
        app.post(format!("/api/terms/{}/{path}", term.id))
            .token(&key)
            .json(body)
    };
    let trial = json!({
        "model": "haiku", "tries": 3, "vague_hits": 0, "word_hits": 3, "plain_hits": 2,
        "vague_reply": "a", "word_reply": "b", "plain_reply": "c",
    });

    post("trial", trial.clone()).await.assert_ok();
    post("trial", with(trial.clone(), json!({ "word_hits": 1 })))
        .await
        .assert_json_path("trial.word_hits", 4)
        .assert_json_path("trial.tries", 6);
    post("trial", with(trial, json!({ "word_hits": 4 })))
        .await
        .assert_unprocessable();
    post(
        "steer",
        json!({ "body": "Mine", "tries": 3, "hits": 2, "vague_hits": 0 }),
    )
    .await
    .assert_ok()
    .assert_json_path("points", 0);

    let round = TermUse::query().first_or_fail().await?;
    assert_eq!(round.outcome.unwrap()["hits"], 2);
    assert_eq!(fresh(&term).await?.level, Some(0));

    Ok(())
}
