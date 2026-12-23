//! Places to use a term, found by the Claude Code on the owner's Mac.

use laravel::prelude::*;
use serde_json::{Value, json};

use super::days;
use crate::models::{Suggestion, Term, TermUse, User};

/// Terms offered to one daily check.
const CANDIDATES: u64 = 8;

/// After a term gets a suggestion, the daily check leaves it alone this long.
const REST_DAYS: i64 = 14;

/// Terms recalled at least once, least used in real prompts first.
pub async fn candidates(user: &User) -> laravel::Result<Vec<Value>> {
    let rested = days::now().minus(REST_DAYS.days());
    let terms = user
        .terms()
        .filter(Term::is_active() & Term::level.ge(1))
        .filter(!Term::suggestions.exists_where(Suggestion::created_at.gt(rested)))
        .order_by(Term::uses.count_where(TermUse::kind.eq(TermUse::REAL)))
        .order_by(Term::reviewed_at.desc())
        .order_by(Term::id.desc())
        .limit(CANDIDATES)
        .get()
        .await?;

    Ok(terms
        .iter()
        .map(|t| json!({ "id": t.id, "term": t.term, "definition": t.definition, "prompt": t.prompt }))
        .collect())
}

/// The latest daily find, until it is used or a day old.
pub async fn current(user: &User) -> laravel::Result<Option<Value>> {
    let found = Suggestion::query()
        .with(Suggestion::term)
        .filter(Suggestion::term_id.is_in(user.terms().filter(Term::is_active()).select_column(Term::id)))
        .filter(Suggestion::origin.eq(Suggestion::DAILY))
        .filter(Suggestion::created_at.gt(days::now().minus(1.day())))
        .order_by(Suggestion::id.desc())
        .first()
        .await?;

    Ok(found.filter(|f| f.used_at.is_none()).map(|f| {
        json!({
            "id": f.id,
            "term_id": f.term_id,
            "project": f.project,
            "place": f.place,
            "why": f.why,
            "prompt": f.prompt,
            "term": f.term.term,
        })
    }))
}
