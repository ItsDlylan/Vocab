#![allow(dead_code)]

use app::models::{ApiKey, Term, User};
use app::services::term_inbox;
use laravel::testing::prelude::*;

/// An account with the starter deck.
pub async fn owner() -> laravel::Result<User> {
    let user = User::factory().create().await?;
    term_inbox::add_starter_deck(&user).await?;

    Ok(user)
}

/// The word as it is stored now.
pub async fn word(user: &User, name: &str) -> laravel::Result<Term> {
    user.terms().filter(Term::term.eq(name)).first_or_fail().await
}

pub async fn fresh(term: &Term) -> laravel::Result<Term> {
    Term::find_or_fail(term.id).await
}

pub async fn menubar_key(user: &User) -> laravel::Result<String> {
    ApiKey::issue(user, "Menu bar app", ApiKey::MENUBAR).await
}

pub async fn grok_key(user: &User) -> laravel::Result<String> {
    ApiKey::issue(user, "Grok bot", ApiKey::GROK).await
}

/// Calls an MCP tool as the Grok bot, and returns whether it failed and what it said.
pub async fn tool(app: &Application, key: &str, name: &str, arguments: serde_json::Value) -> (bool, String) {
    let message = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": name, "arguments": arguments } });
    let response = app.post("/mcp").token(key).json(message).await;
    let result = &response.assert_ok().json()["result"];

    (
        result["isError"].as_bool().unwrap(),
        result["content"][0]["text"].as_str().unwrap().to_owned(),
    )
}
