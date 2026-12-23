//! Adds terms to someone's collection, skipping ones they already have.

use std::collections::HashMap;

use include_dir::{Dir, include_dir};
use laravel::model::{FoundOrCreated, create, update};
use laravel::prelude::*;
use serde::Serialize;

use super::drawing::Drawing;
use super::list_parser::ListedTerm;
use crate::models::{Term, User, squish};

/// The decks and drawings are part of the binary, so a server needs no files beside it.
static DATA: Dir = include_dir!("$CARGO_MANIFEST_DIR/database/data");

/// One incoming term, whether from a deck, a pasted list or the MCP tool.
#[laravel::input]
#[derive(Clone, Debug, Default)]
pub struct NewTerm {
    #[serde(default)]
    #[validate(required, max_length(120))]
    pub term: String,
    #[serde(default)]
    #[validate(required, max_length(2000))]
    pub definition: String,
    #[validate(max_length(1000))]
    pub effect: Option<String>,
    #[validate(max_items(2), each(max_length(500)))]
    pub situations: Option<Vec<String>>,
    #[validate(max_items(10), each(max_length(120)))]
    pub accept: Option<Vec<String>>,
    #[validate(max_items(10), each(max_length(120)))]
    pub also: Option<Vec<String>>,
    #[validate(Drawing)]
    pub picture: Option<String>,
    #[validate(max_length(300))]
    pub picture_note: Option<String>,
    #[serde(default)]
    #[validate(required, max_length(2000))]
    pub prompt: String,
    #[validate(max_length(2000))]
    pub weak_prompt: Option<String>,
    #[validate(max_length(120))]
    pub category: Option<String>,
    #[validate(max_length(255))]
    pub source_title: Option<String>,
    #[validate(url, max_length(2048))]
    pub source_url: Option<String>,
    /// Decks file each term under its own topic.
    #[validate(max_length(120))]
    pub topic: Option<String>,
    #[serde(default)]
    pub common: bool,
}

impl From<ListedTerm> for NewTerm {
    fn from(listed: ListedTerm) -> Self {
        Self {
            term: listed.term,
            category: listed.category,
            definition: listed.definition,
            prompt: listed.prompt.unwrap_or_default(),
            weak_prompt: listed.weak_prompt,
            source_title: listed.source_title,
            source_url: listed.source_url,
            ..Self::default()
        }
    }
}

#[derive(Debug, Default, Serialize)]
pub struct Added {
    pub added: Vec<String>,
    pub duplicates: Vec<String>,
    pub pictures_added: Vec<String>,
}

pub async fn add(
    user: &User,
    items: Vec<NewTerm>,
    topic: Option<&str>,
    origin: &str,
    status: &str,
) -> laravel::Result<Added> {
    let mut result = Added::default();
    // "website ui" joins "Website UI" instead of starting a second topic.
    let known = user
        .terms()
        .filter(Term::topic.is_not_null())
        .pluck(Term::topic)
        .await?;
    let mut topics: HashMap<String, String> = known
        .into_iter()
        .flatten()
        .map(|topic| (topic.to_lowercase(), topic))
        .collect();

    for item in items {
        let name = squish(&item.term);
        let topic = item.topic.as_deref().or(topic).map(squish);
        let topic = topic.map(|topic| topics.entry(topic.to_lowercase()).or_insert(topic).clone());

        let saved = Term::first_or_create(
            Term::user_id.eq(user.id) & Term::key.eq(Term::key_for(&name)),
            create!(Term {
                term: &name,
                topic,
                category: item.category,
                definition: item.definition,
                effect: item.effect,
                situations: item.situations.map(laravel::db::Json),
                accept: item.accept.map(laravel::db::Json),
                also: item.also.map(laravel::db::Json),
                common: item.common,
                picture: item.picture.clone(),
                picture_note: item.picture_note.clone(),
                weak_prompt: item.weak_prompt,
                prompt: item.prompt,
                source_title: item.source_title,
                source_url: item.source_url,
                origin,
                status,
                ..
            }),
        )
        .found_or_created()
        .await?;

        match saved {
            FoundOrCreated::Created(_) => result.added.push(name),
            FoundOrCreated::Found(mut term) => {
                result.duplicates.push(name.clone());
                // Sending a known word again can add its missing picture, and changes nothing else.
                if term.picture.is_none() && item.picture.is_some() {
                    update!(term {
                        picture: item.picture,
                        picture_note: item.picture_note
                    })
                    .await?;
                    result.pictures_added.push(name);
                }
            }
        }
    }

    Ok(result)
}

/// The terms of a deck in `database/data`, with their drawings.
pub fn deck(name: &str) -> Option<Vec<NewTerm>> {
    let file = DATA.get_file(format!("{name}.json"))?;
    let mut items: Vec<NewTerm> = serde_json::from_slice(file.contents()).expect("a deck of valid terms");
    for item in &mut items {
        let drawing = DATA.get_file(format!("pictures/{}.svg", item.term.slug()));
        item.picture = drawing.and_then(|file| file.contents_utf8()).map(str::to_owned);
    }

    Some(items)
}

pub async fn add_starter_deck(user: &User) -> laravel::Result<Added> {
    add(
        user,
        deck("starter").expect("the starter deck"),
        None,
        "starter",
        Term::ACTIVE,
    )
    .await
}
