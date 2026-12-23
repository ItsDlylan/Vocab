mod common;

use app::models::{ApiKey, Term, TermUse, User};
use app::services::drawing::Drawing;
use common::{grok_key, menubar_key, owner, tool, word};
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::Value;

const SVG: &str =
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 180"><circle cx="9" cy="9" r="5"/></svg>"#;

/// Creates a key on the settings page, which shows it once.
async fn key(app: &Application, user: &User, kind: &str) -> String {
    let response = app
        .post("/settings/connections")
        .acting_as(user)
        .form([("kind", kind)])
        .await;
    response.assert_redirect_to("/settings/connections");
    let page = app
        .get("/settings/connections")
        .with_cookies_from(&response)
        .acting_as(user)
        .await;
    let mut key = String::new();
    page.assert_inertia()
        .equals("newKey.kind", kind)
        .satisfies("newKey.value", |value: String| {
            key = value;
            true
        });

    key
}

fn rpc(app: &Application, key: &str, method: &str, params: Value) -> laravel::testing::TestRequest {
    app.post("/mcp")
        .token(key)
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }))
}

#[laravel::test]
async fn the_grok_and_claude_keys_open_mcp_and_nothing_else(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    for (kind, name) in [("grok", "Grok bot"), ("claude", "Claude")] {
        let key = key(&app, &user, kind).await;
        assert_eq!(
            user.api_keys().order_by(ApiKey::id.desc()).first_or_fail().await?.name,
            name
        );
        rpc(&app, &key, "tools/list", json!({}))
            .await
            .assert_ok()
            .assert_json_count_at("result.tools", 5);
        app.get("/api/study").token(&key).await.assert_forbidden();
    }

    Ok(())
}

#[laravel::test]
async fn mcp_clients_can_start_a_session(app: Application) -> laravel::Result<()> {
    let key = grok_key(&owner().await?).await?;
    rpc(
        &app,
        &key,
        "initialize",
        json!({ "protocolVersion": "2025-06-18", "capabilities": {} }),
    )
    .await
    .assert_ok()
    .assert_json_path("result.protocolVersion", "2025-06-18")
    .assert_json_path("result.serverInfo.name", "Vocab");
    app.post("/mcp")
        .token(&key)
        .json(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))
        .await
        .assert_status(202);
    rpc(&app, &key, "ping", json!({}))
        .await
        .assert_json_path("result", json!({}));
    rpc(&app, &key, "nope", json!({}))
        .await
        .assert_json_path("error.code", -32601);
    rpc(&app, &key, "tools/call", json!({ "name": "nope" }))
        .await
        .assert_json_path("error.code", -32602);

    Ok(())
}

#[laravel::test]
async fn the_menu_bar_key_opens_the_study_api_and_nothing_else(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let key = key(&app, &user, "menubar").await;
    let study = app.get("/api/study").token(&key).await;
    let id = study.assert_ok().json()["card"]["id"].as_i64().unwrap();

    let term = Term::find_or_fail(id).await?.term;
    app.post(format!("/api/terms/{id}/answer"))
        .token(&key)
        .json(json!({ "answer": term }))
        .await
        .assert_ok()
        .assert_json_path("term.term", &term);
    app.post(format!("/api/terms/{id}/used"))
        .token(&key)
        .json(json!({ "body": "My real prompt" }))
        .await
        .assert_ok()
        .assert_json_path("used_days", 1)
        .assert_json_path("points", 0);
    assert_eq!(
        TermUse::query().first_or_fail().await?.body.as_deref(),
        Some("My real prompt")
    );
    rpc(&app, &key, "tools/list", json!({})).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn a_removed_or_missing_key_is_refused(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let key = menubar_key(&user).await?;
    app.get("/api/study").token(&key).await.assert_ok();
    let row = user.api_keys().first_or_fail().await?;
    assert!(row.last_used_at.is_some());

    let stranger = User::factory().create().await?;
    app.delete(format!("/settings/connections/{}", row.id))
        .acting_as(&stranger)
        .await;
    app.get("/api/study").token(&key).await.assert_ok();
    app.delete(format!("/settings/connections/{}", row.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/settings/connections");
    app.get("/api/study").token(&key).await.assert_unauthorized();
    app.post("/mcp").json(json!({})).await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn grok_can_add_terms_to_the_inbox(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let key = grok_key(&user).await?;
    let situations = ["Music drowns out the voice.", "You want the song quieter under speech."];
    let terms = json!([
        { "situations": situations, "term": "Ducking", "definition": "Lowering music under speech.", "prompt": "Duck the music.", "source_url": "https://example.com" },
        { "situations": situations, "term": " IDEMPOTENT ", "definition": "Changed", "prompt": "Changed" },
    ]);

    let (failed, text) = tool(&app, &key, "add-terms", json!({ "topic": "Audio", "terms": terms })).await;
    assert!(
        !failed && text.contains(r#""added":["Ducking"]"#) && text.contains(r#""duplicates":["IDEMPOTENT"]"#),
        "{text}"
    );
    let term = word(&user, "Ducking").await?;
    assert_eq!(
        (term.status.as_str(), term.origin.as_str(), term.topic.as_deref()),
        ("inbox", "grok", Some("Audio"))
    );
    assert_ne!(word(&user, "Idempotent").await?.definition, "Changed");

    Ok(())
}

#[laravel::test]
async fn grok_can_send_pictures_and_add_one_to_a_known_word(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let key = grok_key(&user).await?;
    let item = |term: &str, picture: &str| json!({ "term": term, "definition": "Changed", "prompt": "p", "situations": ["a", "b"], "picture": picture, "picture_note": "A dot." });
    let send = async |terms: Value| tool(&app, &key, "add-terms", json!({ "topic": "Shaders", "terms": terms })).await;

    let (failed, text) = send(json!([
        item("Fresnel", SVG),
        item("Idempotent", SVG),
        item("Hitstop", SVG)
    ]))
    .await;
    assert!(!failed && text.contains(r#""pictures_added":["Idempotent"]"#), "{text}");
    assert_eq!(word(&user, "Fresnel").await?.picture.as_deref(), Some(SVG));
    let known = word(&user, "Idempotent").await?;
    assert_eq!(known.picture_note.as_deref(), Some("A dot."));
    assert_ne!(known.definition, "Changed");
    assert_ne!(word(&user, "Hitstop").await?.picture.as_deref(), Some(SVG));

    let huge = SVG.replace("</svg>", &format!("<!--{}--></svg>", "x".repeat(40_000)));
    for bad in [
        "",
        "https://example.com/a.png",
        r#"<svg viewBox="0 0 1 1"/>"#,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1">"#,
        r#"<!DOCTYPE svg><svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1"/>"#,
        "<html/>",
        &huge,
    ] {
        assert!(Drawing::problem(bad).is_some(), "{}", &bad[..bad.len().min(80)]);
    }
    assert!(send(json!([item("Bloom", "<html/>")])).await.0);

    Ok(())
}

#[laravel::test]
async fn grok_cannot_send_unsafe_links_or_incomplete_terms(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let key = grok_key(&user).await?;
    let good = json!({ "situations": ["a", "b"], "term": "X", "definition": "d", "prompt": "p" });
    for change in [
        json!({ "source_url": "javascript:alert(1)" }),
        json!({ "situations": ["a"] }),
        json!({ "situations": null }),
        json!({ "prompt": "" }),
    ] {
        let mut bad = good.clone();
        bad.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
        let (failed, text) = tool(&app, &key, "add-terms", json!({ "topic": "T", "terms": [bad] })).await;
        assert!(failed, "{text}");
    }
    assert!(!user.terms().filter(Term::key.eq("x")).exists().await?);

    Ok(())
}

#[laravel::test]
async fn grok_can_read_progress_and_log_a_use(app: Application) -> laravel::Result<()> {
    let key = grok_key(&owner().await?).await?;

    let (failed, text) = tool(&app, &key, "log-use", json!({ "term": "idempotent" })).await;
    assert!(!failed && text.contains(r#""days_used_in_last_30":1"#), "{text}");
    assert!(tool(&app, &key, "log-use", json!({ "term": "nonsense" })).await.0);
    let (failed, text) = tool(&app, &key, "get-progress", json!({})).await;
    assert!(!failed);
    for part in [
        r#""days_used_in_last_30":1"#,
        "Tracer bullet",
        r#""topics":["Coding","Directing agents""#,
    ] {
        assert!(text.contains(part), "{part}");
    }

    Ok(())
}

#[laravel::test]
async fn grok_uploads_an_image_through_a_link(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = owner().await?;
    let key = grok_key(&user).await?;
    let link = async |term: &str| {
        let (failed, text) = tool(&app, &key, "add-image", json!({ "term": term })).await;
        assert!(!failed, "{text}");
        serde_json::from_str::<Value>(&text).unwrap()["upload_url"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let upload = |link: &str, bytes: &'static [u8]| app.put(link).body(bytes);
    let first = link("hitstop").await;

    upload(&first, b"<html></html>").await.assert_unprocessable();
    app.put(first.split('?').next().unwrap())
        .body(&b"\x89PNG\r\n\x1a\nx"[..])
        .await
        .assert_forbidden();
    upload(&first, b"\x89PNG\r\n\x1a\nfirst").await.assert_ok();
    let old = word(&user, "Hitstop").await?.image.unwrap();
    disk.assert_contents(&format!("images/{old}"), b"\x89PNG\r\n\x1a\nfirst")
        .await;

    upload(&first, b"\xFF\xD8\xFFsecond").await.assert_ok();
    let new = word(&user, "Hitstop").await?.image.unwrap();
    disk.assert_missing(&format!("images/{old}")).await;
    app.get(format!("/images/{new}"))
        .await
        .assert_ok()
        .assert_header("content-type", "image/jpeg");
    app.get("/images/..%2F..%2Fsecret").await.assert_not_found();
    app.get("/library")
        .acting_as(&user)
        .await
        .assert_inertia()
        .satisfies("terms", |terms: Vec<Value>| {
            terms.iter().any(|t| {
                t["image"]
                    .as_str()
                    .is_some_and(|url| url.ends_with(&format!("/images/{new}")))
            })
        });
    let (_, progress) = tool(&app, &key, "get-progress", json!({})).await;
    let progress: Value = serde_json::from_str(&progress).unwrap();
    let needs = progress["needs_image"].as_array().unwrap();
    assert!(!needs.is_empty() && !needs.contains(&json!("Hitstop")));

    app.travel(31.minutes());
    upload(&first, b"\x89PNG\r\n\x1a\nlate").await.assert_forbidden();
    app.delete(format!("/terms/{}", word(&user, "Hitstop").await?.id))
        .acting_as(&user)
        .await;
    disk.assert_missing(&format!("images/{new}")).await;
    assert!(tool(&app, &key, "add-image", json!({ "term": "nonsense" })).await.0);

    Ok(())
}
