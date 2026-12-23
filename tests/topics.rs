mod common;

use app::models::{Term, Topic, TopicDraft, User};
use common::{grok_key, owner, tool, word};
use laravel::http::client;
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::Value;

const URL: &str = "https://grok.example/hook";
const WATER: &str = "Water shaders for stylized games";

async fn connected() -> laravel::Result<User> {
    let mut user = owner().await?;
    update!(user {
        grok_webhook_url: URL,
        grok_webhook_key: "s3cret"
    })
    .await?;
    User::find_or_fail(user.id).await
}

fn option(name: &str) -> Value {
    json!({ "name": name, "goal": "Ask for water that reads well.", "covers": "Surface and foam, not boats.", "examples": ["Caustics", "Depth fade"] })
}

fn list(topic: &str, request: i64) -> Value {
    json!({ "topic": topic, "request_id": request, "terms": [{ "term": "Caustics", "definition": "d", "prompt": "p", "situations": ["a", "b"] }] })
}

#[laravel::test]
async fn a_rough_idea_becomes_a_topic_whose_title_the_words_are_for(app: Application) -> laravel::Result<()> {
    let http = client::fake().with(URL, 200);
    let user = connected().await?;
    let key = grok_key(&user).await?;

    app.post("/topics/shape")
        .acting_as(&user)
        .form([("idea", "nice water")])
        .await
        .assert_redirect_to("/topics/new");
    let draft = user.topic_drafts().first_or_fail().await?;
    http.assert_sent(|sent| {
        let body = sent.data();
        body["event"] == "topics_requested" && body["topic"] == "nice water" && body["request_id"] == draft.id
    });
    app.post("/topics/shape")
        .acting_as(&user)
        .form([("idea", "again")])
        .await
        .assert_invalid(&["grok"]);

    let answer = json!({ "request_id": draft.id, "topics": [option(WATER), option("Foam")] });
    let (failed, text) = tool(&app, &key, "suggest-topics", answer).await;
    assert!(!failed, "{text}");
    app.get("/topics/new")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("new-topic")
        .equals("draft.state", "answered")
        .equals("draft.options.0.name", WATER);

    app.post("/topics")
        .acting_as(&user)
        .json(json!({ "name": WATER, "goal": "Good water", "covers": "Not boats", "count": 10 }))
        .await
        .assert_redirect();
    assert_eq!(TopicDraft::query().count().await?, 0);
    let request = user.word_requests().first_or_fail().await?;
    http.assert_sent(|sent| {
        let body = sent.data();
        body["event"] == "words_requested"
            && body["topic"] == WATER
            && body["goal"] == "Good water"
            && body["covers"] == "Not boats"
            && body["task"]
                .as_str()
                .is_some_and(|task| task.contains("exactly as written"))
    });

    // The bot's own name for it doesn't matter.
    let (failed, _) = tool(&app, &key, "add-terms", list("Shaders", request.id)).await;
    assert!(!failed);
    assert_eq!(word(&user, "Caustics").await?.topic.as_deref(), Some(WATER));
    app.get("/library")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("topics.0.name", WATER)
        .equals(&format!("waiting.{WATER}"), 1);
    let (_, progress) = tool(&app, &key, "get-progress", json!({})).await;
    assert!(progress.contains("Good water"), "{progress}");

    Ok(())
}

#[laravel::test]
async fn bad_suggestions_are_refused(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(URL, 200);
    let (user, other) = (connected().await?, owner().await?);
    app.post("/topics/shape")
        .acting_as(&user)
        .form([("idea", "water")])
        .await;
    let draft = user.topic_drafts().first_or_fail().await?;
    let key = grok_key(&user).await?;

    for topics in [
        json!([]),
        json!([{ "name": "Water" }]),
        json!([option(&"x".repeat(121))]),
    ] {
        let (failed, text) = tool(
            &app,
            &key,
            "suggest-topics",
            json!({ "request_id": draft.id, "topics": topics }),
        )
        .await;
        assert!(failed, "{text}");
    }
    let good = json!({ "request_id": draft.id, "topics": [option(WATER)] });
    assert!(tool(&app, &grok_key(&other).await?, "suggest-topics", good).await.0);
    assert!(TopicDraft::find_or_fail(draft.id).await?.options.is_none());

    Ok(())
}

#[laravel::test]
async fn a_silent_or_unreachable_bot_can_be_asked_again(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(URL, client::sequence().push(401).push(200).push(200));
    let user = connected().await?;
    let shape = || app.post("/topics/shape").acting_as(&user).form([("idea", "water")]);

    shape().await.assert_invalid_messages(&[("grok", "key")]);
    assert_eq!(TopicDraft::query().count().await?, 0);
    shape().await.assert_valid(&["grok"]);
    app.travel(16.minutes());
    app.get("/topics/new")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("draft.state", "late");
    shape().await.assert_valid(&["grok"]);
    assert_eq!(TopicDraft::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_topic_works_without_grok_and_never_twice(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let store = |body: Value| app.post("/topics").acting_as(&user).json(body);

    store(json!({ "name": " Water   shaders ", "count": 5 }))
        .await
        .assert_redirect();
    let topic = user.topics().first_or_fail().await?;
    assert_eq!(topic.name, "Water shaders");
    assert_eq!(user.word_requests().count().await?, 0);
    store(json!({ "name": "water shaders" }))
        .await
        .assert_invalid(&["name"]);
    store(json!({ "name": "CODING" })).await.assert_invalid(&["name"]);
    app.get("/library?topic=Water%20shaders")
        .acting_as(&user)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn editing_and_merging_keep_words_and_descriptions_together(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let edit = |from: &str, to: &str, goal: &str| {
        app.patch("/topics")
            .acting_as(&user)
            .json(json!({ "from": from, "to": to, "goal": goal, "covers": null }))
    };

    edit("Game design", "Game feel", "Snappy jumps").await.assert_redirect();
    let topic = user.topics().first_or_fail().await?;
    assert_eq!(
        (topic.name.as_str(), topic.goal.as_deref()),
        ("Game feel", Some("Snappy jumps"))
    );
    assert!(user.terms().filter(Term::topic.eq("Game feel")).exists().await?);

    // Only the capitals change, so it is the same topic.
    edit("Game feel", "Game Feel", "Snappy jumps").await.assert_redirect();
    assert_eq!(user.topics().first_or_fail().await?.name, "Game Feel");

    // Into a topic that is only a label, spelled another way.
    edit("Game Feel", "coding", "Snappy jumps")
        .await
        .assert_redirect_to("/library?topic=Coding");
    assert_eq!(Topic::query().count().await?, 0);
    assert!(!user.terms().filter(Term::topic.eq("Game Feel")).exists().await?);

    Ok(())
}

#[laravel::test]
async fn only_your_own_empty_topics_can_be_removed(app: Application) -> laravel::Result<()> {
    let (user, other) = (owner().await?, owner().await?);
    app.post("/topics")
        .acting_as(&user)
        .json(json!({ "name": "Water" }))
        .await;
    app.patch("/topics")
        .acting_as(&user)
        .json(json!({ "from": "Coding", "to": "Coding", "goal": "g" }))
        .await;
    let id = async |name: &str| {
        Ok::<_, laravel::Error>(user.topics().filter(Topic::name.eq(name)).first_or_fail().await?.id)
    };
    let (empty, full) = (id("Water").await?, id("Coding").await?);

    app.delete(format!("/topics/{empty}"))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.delete(format!("/topics/{full}"))
        .acting_as(&user)
        .await
        .assert_invalid(&["topic"]);
    app.delete(format!("/topics/{empty}"))
        .acting_as(&user)
        .await
        .assert_redirect_to("/library");
    assert_eq!(Topic::query().count().await?, 1);

    Ok(())
}
