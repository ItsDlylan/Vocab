mod common;

use app::models::{Term, TermUse, User};
use app::services::term_inbox::{self, NewTerm};
use common::{fresh, owner};
use laravel::testing::prelude::*;

async fn topics(user: &User) -> laravel::Result<Vec<String>> {
    let mut topics: Vec<String> = user.terms().pluck(Term::topic).await?.into_iter().flatten().collect();
    topics.sort();
    topics.dedup();

    Ok(topics)
}

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    for url in ["/today", "/library", "/inbox", "/settings/connections"] {
        app.get(url).await.assert_redirect_to("/login");
    }
}

#[laravel::test]
async fn a_card_is_answered_and_a_prompt_kept(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let term = user.terms().order_by(Term::id).first_or_fail().await?;

    app.post(format!("/terms/{}/answer", term.id))
        .acting_as(&user)
        .json(json!({ "answer": term.term }))
        .await
        .assert_ok()
        .assert_json_path("result", "correct")
        .assert_json_path("term.prompt", &term.prompt);
    app.post(format!("/terms/{}/practice", term.id))
        .acting_as(&user)
        .json(json!({ "body": "My prompt" }))
        .await
        .assert_ok();

    assert_eq!(term.uses().first_or_fail().await?.body.as_deref(), Some("My prompt"));
    app.get("/library")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("library")
        .has_count("terms", 42);
    app.get("/progress")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("progress")
        .has_count("recall", 4);

    Ok(())
}

#[laravel::test]
async fn the_library_opens_a_topic(app: Application) -> laravel::Result<()> {
    let user = owner().await?;

    app.get("/library?topic=Website%20UI")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("library")
        .equals("topic", "Website UI")
        .has("grok")
        .missing("terms.0.key")
        .missing("terms.0.user_id")
        .missing("terms.0.trials");
    app.get("/library")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("topic", json!(null));

    Ok(())
}

#[laravel::test]
async fn renaming_a_topic_to_another_merges_them_for_one_person_only(app: Application) -> laravel::Result<()> {
    let (user, other) = (owner().await?, owner().await?);

    app.patch("/topics")
        .acting_as(&user)
        .form([("from", "Game design"), ("to", "Coding")])
        .await
        .assert_redirect_to("/library?topic=Coding");

    assert_eq!(topics(&user).await?, ["Coding", "Directing agents", "Website UI"]);
    assert_eq!(
        topics(&other).await?,
        ["Coding", "Directing agents", "Game design", "Website UI"]
    );

    Ok(())
}

#[laravel::test]
async fn a_topic_in_other_capitals_joins_the_existing_one(_app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let item = NewTerm {
        term: "Skeleton screen".into(),
        definition: "d".into(),
        prompt: "p".into(),
        ..NewTerm::default()
    };
    term_inbox::add(&user, vec![item], Some(" website  ui"), "grok", Term::INBOX).await?;

    assert_eq!(
        common::word(&user, "Skeleton screen").await?.topic.as_deref(),
        Some("Website UI")
    );

    Ok(())
}

#[laravel::test]
async fn a_pasted_list_goes_through_the_inbox(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let paste = || {
        app.post("/inbox")
            .acting_as(&user)
            .form([("list", include_str!("fixtures/grok-list.md"))])
    };

    paste().await.assert_session_has("status", "3 added.");
    paste()
        .await
        .assert_session_has("status", "0 added, 3 already in your collection.");
    app.get("/inbox")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("terms", 3)
        .equals("inboxCount", 3);

    let ids = user
        .terms()
        .filter(Term::status.eq(Term::INBOX))
        .order_by(Term::id)
        .pluck(Term::id)
        .await?;
    let decide = |ids: &[i64], status| {
        app.patch("/terms")
            .acting_as(&user)
            .json(json!({ "ids": ids, "status": status }))
    };
    decide(&ids[..2], "active").await.assert_redirect();
    decide(&ids[2..], "skipped").await.assert_redirect();
    decide(&ids, "inbox").await.assert_invalid(&["status"]);
    app.get("/today")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("card.cue.kind", "meaning")
        .equals("inbox", 0);

    Ok(())
}

#[laravel::test]
async fn a_bad_list_explains_itself_and_adds_nothing(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let paste = |list| app.post("/inbox").acting_as(&user).form([("list", list)]);

    paste("hello").await.assert_invalid(&["list"]);
    paste("- **Good**: Fine.\n  Prompt: ok\n- **Bad**: No prompt.")
        .await
        .assert_invalid_messages(&[("list", "\"Bad\" has a missing or invalid prompt. Nothing was added.")]);
    paste("- **Good**: Fine.\n  Prompt: ok\n  Source: [x](https://)")
        .await
        .assert_session_has("status", "1 added.");
    assert_eq!(user.terms().filter(Term::status.eq(Term::INBOX)).count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn other_peoples_terms_are_off_limits(app: Application) -> laravel::Result<()> {
    let term = owner().await?.terms().first_or_fail().await?;
    let other = User::factory().create().await?;

    app.post(format!("/terms/{}/answer", term.id))
        .acting_as(&other)
        .json(json!({}))
        .await
        .assert_forbidden();
    app.post(format!("/terms/{}/used", term.id))
        .acting_as(&other)
        .await
        .assert_forbidden();
    app.delete(format!("/terms/{}", term.id))
        .acting_as(&other)
        .await
        .assert_forbidden();
    app.patch("/terms")
        .acting_as(&other)
        .json(json!({ "ids": [term.id], "status": "skipped" }))
        .await;
    assert_eq!(fresh(&term).await?.status, Term::ACTIVE);
    assert_eq!(TermUse::query().count().await?, 0);

    Ok(())
}
