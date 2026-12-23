use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{Validate, ValidationError, invalid};
use serde_json::{Value, json};

use super::own;
use crate::config::vocab::LEARNED_DAYS;
use crate::models::{Suggestion, Term, TermUse, User};
use crate::services::grok_bot::{self, AskGrok};
use crate::services::images;
use crate::services::list_parser;
use crate::services::term_inbox::{self, NewTerm};

#[laravel::query]
pub struct Shelf {
    topic: Option<String>,
}

pub async fn index(user: Authenticated<User>, Query(shelf): Query<Shelf>) -> laravel::Result<Page> {
    let terms = user
        .terms()
        .filter(Term::status.ne(Term::INBOX))
        .with(Term::uses.query(|uses| uses.order_by(TermUse::created_at.desc()).order_by(TermUse::id.desc())))
        .with(Term::suggestions.query(|found| found.order_by(Suggestion::id.desc())))
        .with(Term::trials)
        .order_by(Term::key)
        .get()
        .await?;
    let terms = terms.iter().map(listing).collect::<laravel::Result<Vec<_>>>()?;

    Ok(inertia::render(
        "library",
        props! {
            terms,
            topic => shelf.topic.filter(|topic| !topic.is_empty()),
            grok => grok_bot::status(&user).await?,
            learnedDays => LEARNED_DAYS,
        },
    ))
}

/// A term with its tests added up instead of listed.
fn listing(term: &Term) -> laravel::Result<Value> {
    let mut listing = serde_json::to_value(term)?;
    if let Some(fields) = listing.as_object_mut() {
        fields.remove("trials");
        fields.insert("trial".to_owned(), json!(term.trial_summary()));
    }

    Ok(listing)
}

pub async fn inbox(user: Authenticated<User>) -> laravel::Result<Page> {
    let mut topics = user
        .terms()
        .filter(Term::topic.is_not_null())
        .pluck(Term::topic)
        .await?;
    topics.sort();
    topics.dedup();

    Ok(inertia::render(
        "inbox",
        props! {
            terms => user.terms().filter(Term::status.eq(Term::INBOX)).order_by(Term::id).get().await?,
            grok => grok_bot::status(&user).await?,
            topics,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct SetStatus {
    #[validate(required)]
    ids: Vec<i64>,
    #[validate(required, one_of([Term::ACTIVE, Term::SKIPPED]))]
    status: String,
}

/// Approve or skip terms, or bring a skipped one back.
pub async fn set_status(user: Authenticated<User>, Valid(form): Valid<SetStatus>) -> laravel::Result<Redirect> {
    update!(user.terms().filter(Term::id.is_in(form.ids)) { status: form.status }).await?;

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct RenameTopic {
    #[validate(max_length(120))]
    from: Option<String>,
    #[validate(required, max_length(120))]
    to: String,
}

/// Rename a topic. Using the name of another one merges the two.
pub async fn rename_topic(user: Authenticated<User>, Valid(form): Valid<RenameTopic>) -> laravel::Result<Redirect> {
    let from = match &form.from {
        Some(from) => Term::topic.eq(from),
        None => Term::topic.is_null(),
    };
    update!(user.terms().filter(from) { topic: &form.to }).await?;

    Ok(redirect!(index).with_query([("topic", &form.to)]))
}

#[laravel::input]
#[validate(authenticated)]
pub struct PastedList {
    #[validate(required, max_length(100_000))]
    list: String,
}

pub async fn import(user: Authenticated<User>, Valid(form): Valid<PastedList>) -> laravel::Result<Redirect> {
    let list = list_parser::parse(&form.list);
    if list.terms.is_empty() {
        invalid!(list => "No terms found. Each one should look like \"- **Term**: definition\", with a Prompt line under it.");
    }
    let terms: Vec<NewTerm> = list.terms.into_iter().map(NewTerm::from).collect();
    for term in &terms {
        match term.validate().await {
            Ok(()) => {}
            Err(ValidationError::Failed(error)) => return Err(error),
            Err(ValidationError::Invalid(errors)) => {
                // Point at the term by name; "terms.3.prompt" means nothing to a person.
                let field = errors
                    .errors()
                    .into_iter()
                    .next()
                    .map_or(String::new(), |(field, _)| field.replace('_', " "));
                invalid!(list => format!("\"{}\" has a missing or invalid {field}. Nothing was added.", term.term));
            }
        }
    }

    let result = term_inbox::add(&user, terms, list.topic.as_deref(), "import", Term::INBOX).await?;
    let known = match result.duplicates.len() {
        0 => String::new(),
        count => format!(", {count} already in your collection"),
    };

    Ok(Redirect::back().with("status", format!("{} added{known}.", result.added.len())))
}

/// Ask the Grok bot for more words.
pub async fn ask(user: Authenticated<User>, Valid(form): Valid<AskGrok>) -> laravel::Result<Redirect> {
    grok_bot::ask(&user, &form).await?;

    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, term: Term) -> laravel::Result<Redirect> {
    own(&user, &term)?;
    let image = term.image.clone();
    term.delete().await?;
    if let Some(image) = image {
        images::remove(&image).await?;
    }

    Ok(Redirect::back())
}
