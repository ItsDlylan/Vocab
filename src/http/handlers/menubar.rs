//! What the menu bar app talks to. It runs Claude on the Mac and keeps the results here.

use std::collections::HashMap;

use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde_json::{Value, json};

use super::own;
use super::today::{Extra, Used};
use crate::models::{Suggestion, Term, TermUse, Trial, User};
use crate::services::grok_bot::{self, AskGrok};
use crate::services::{days, study as studying, suggestions};

type Reply = laravel::Result<Json<Value>>;

pub async fn study(user: Authenticated<User>, Query(extra): Query<Extra>) -> Reply {
    Ok(Json(studying::snapshot(&user, extra.wanted()).await?))
}

pub async fn ask(user: Authenticated<User>, Valid(form): Valid<AskGrok>) -> Reply {
    grok_bot::ask(&user, &form).await?;

    Ok(Json(studying::snapshot(&user, false).await?))
}

pub async fn mark_used(
    user: Authenticated<User>,
    term: Term,
    Query(extra): Query<Extra>,
    Valid(form): Valid<Used>,
) -> Reply {
    own(&user, &term)?;
    studying::report_use(&term, form.body.as_deref()).await?;

    Ok(Json(studying::snapshot(&user, extra.wanted()).await?))
}

/// The words to look for in real prompts, for the hook and /sharpen on the Mac.
pub async fn words(user: Authenticated<User>) -> Reply {
    let terms = user.terms().filter(Term::is_active()).order_by(Term::key).get().await?;
    let words: Vec<_> = terms
        .iter()
        .map(|t| json!({ "id": t.id, "term": t.term, "definition": t.definition, "phrases": t.phrases() }))
        .collect();

    Ok(Json(json!({ "words": words })))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Detected {
    #[validate(max_items(500))]
    uses: Vec<DetectedUse>,
}

#[laravel::input]
pub struct DetectedUse {
    term_id: i64,
    #[validate(min_value(0))]
    at: i64,
    prompted: bool,
}

/// Uses the hook found. The prompts themselves never leave the Mac.
pub async fn detected(user: Authenticated<User>, Valid(form): Valid<Detected>) -> Reply {
    let latest = days::now().as_second() + 300;
    if let Some(index) = form.uses.iter().position(|found| found.at > latest) {
        invalid!(format!("uses.{index}.at") => "The time can't be in the future.");
    }

    let mut uses = form.uses;
    uses.sort_by_key(|found| found.at);
    let ids: Vec<i64> = uses.iter().map(|found| found.term_id).collect();
    let terms = user.terms().filter(Term::id.is_in(ids)).get().await?;
    let terms: HashMap<i64, Term> = terms.into_iter().map(|term| (term.id, term)).collect();

    let mut recorded = 0;
    for found in &uses {
        if let Some(term) = terms.get(&found.term_id) {
            let at = Timestamp::from_second(found.at)?;
            recorded += usize::from(studying::detect_use(term, at, found.prompted).await?.is_some());
        }
    }

    Ok(Json(json!({ "recorded": recorded })))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Steered {
    #[validate(required, max_length(5000))]
    body: String,
    #[validate(between(1, 10))]
    tries: i64,
    #[validate(min_value(0), lte(tries))]
    hits: i64,
    #[validate(min_value(0), lte(tries))]
    vague_hits: i64,
}

/// The result of a round: the owner's own prompt against the vague one.
pub async fn steered(user: Authenticated<User>, term: Term, Valid(form): Valid<Steered>) -> Reply {
    own(&user, &term)?;
    let outcome = json!({ "tries": form.tries, "hits": form.hits, "vague_hits": form.vague_hits });
    create!(TermUse {
        term_id: term.id,
        kind: TermUse::STEER,
        body: form.body,
        outcome
    })
    .await?;

    Ok(Json(studying::snapshot(&user, false).await?))
}

pub async fn candidates(user: Authenticated<User>) -> Reply {
    Ok(Json(json!({ "candidates": suggestions::candidates(&user).await? })))
}

#[laravel::input(fills = Suggestion)]
#[validate(authenticated)]
pub struct Found {
    #[validate(required, one_of([Suggestion::DAILY, Suggestion::ASKED]))]
    origin: String,
    #[validate(required, max_length(255))]
    project: String,
    #[validate(required, max_length(5000))]
    place: String,
    #[validate(required, max_length(5000))]
    why: String,
    #[validate(required, max_length(5000))]
    prompt: String,
}

pub async fn suggest(user: Authenticated<User>, term: Term, Valid(form): Valid<Found>) -> Reply {
    own(&user, &term)?;
    create!(Suggestion {
        term_id: term.id,
        ..form
    })
    .await?;

    Ok(Json(studying::snapshot(&user, false).await?))
}

#[laravel::input(fills = Trial)]
#[validate(authenticated)]
pub struct NewTrial {
    #[validate(required, max_length(60))]
    model: String,
    #[validate(between(1, 10))]
    tries: i64,
    #[validate(min_value(0), lte(tries))]
    vague_hits: i64,
    #[validate(min_value(0), lte(tries))]
    word_hits: i64,
    #[validate(min_value(0), lte(tries))]
    plain_hits: i64,
    #[validate(required, max_length(10000))]
    vague_reply: String,
    #[validate(required, max_length(10000))]
    word_reply: String,
    #[validate(required, max_length(10000))]
    plain_reply: String,
}

/// Keeps every test of a word on Claude.
pub async fn trial(user: Authenticated<User>, mut term: Term, Valid(form): Valid<NewTrial>) -> Reply {
    own(&user, &term)?;
    create!(Trial {
        term_id: term.id,
        ..form
    })
    .await?;
    term.load(Term::trials).await?;

    Ok(Json(json!({ "trial": term.trial_summary() })))
}
