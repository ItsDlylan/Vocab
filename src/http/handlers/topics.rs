//! Making, describing and removing topics.

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use super::library;
use crate::models::{Term, Topic, User, squish};
use crate::services::grok_bot::{self, AskGrok};
use crate::services::topics::{self, Brief};

#[laravel::query]
pub struct Start {
    idea: Option<String>,
}

pub async fn new(user: Authenticated<User>, Query(start): Query<Start>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "new-topic",
        props! {
            idea => start.idea.unwrap_or_default(),
            draft => grok_bot::draft(&user).await?,
            connected => grok_bot::connected(&user),
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Idea {
    #[validate(required, max_length(500))]
    idea: String,
}

/// Ask the Grok bot to turn a rough idea into topics.
pub async fn shape(user: Authenticated<User>, Valid(form): Valid<Idea>) -> laravel::Result<Redirect> {
    grok_bot::shape(&user, &form.idea).await?;

    Ok(redirect!(new))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewTopic {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(max_length(500))]
    goal: Option<String>,
    #[validate(max_length(1000))]
    covers: Option<String>,
    /// How many words to ask for right away.
    #[validate(between(1, 20))]
    count: Option<i64>,
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewTopic>) -> laravel::Result<Redirect> {
    let name = squish(&form.name);
    let key = Term::key_for(&name);
    if let Some(known) = topics::names(&user).await?.get(&key) {
        invalid!(name => format!("You already have a topic called {known}."));
    }

    create!(Topic {
        user_id: user.id,
        name: &name,
        key,
        goal: form.goal,
        covers: form.covers
    })
    .await?;
    user.topic_drafts().delete().await?;

    let opened = redirect!(library::index).with_query([("topic", &name)]);
    let Some(count) = form.count else { return Ok(opened) };
    let ask = AskGrok {
        topic: Some(name.clone()),
        count,
    };

    // The topic is made either way, so a problem here is news and not a form error.
    Ok(match grok_bot::request_words(&user, &ask).await? {
        Ok(_) => opened,
        Err(problem) => opened.with(
            "status",
            format!("The topic is ready, but no words are coming yet. {problem}"),
        ),
    })
}

#[laravel::input]
#[validate(authenticated)]
pub struct ChangeTopic {
    #[validate(max_length(120))]
    from: Option<String>,
    #[validate(required, max_length(120))]
    to: String,
    #[validate(max_length(500))]
    goal: Option<String>,
    #[validate(max_length(1000))]
    covers: Option<String>,
}

pub async fn update(user: Authenticated<User>, Valid(form): Valid<ChangeTopic>) -> laravel::Result<Redirect> {
    let brief = Brief {
        goal: form.goal,
        covers: form.covers,
    };
    let name = db::transaction(async |_| topics::change(&user, form.from.as_deref(), &form.to, brief).await).await?;

    Ok(redirect!(library::index).with_query([("topic", &name)]))
}

/// Remove a topic that has no words.
pub async fn destroy(user: Authenticated<User>, Params(topic): Params<i64>) -> laravel::Result<Redirect> {
    let topic = user.topics().filter(Topic::id.eq(topic)).first_or_fail().await?;
    if user.terms().filter(Term::topic.eq(&topic.name)).exists().await? {
        invalid!(topic => "This topic has words. Move or delete them first.");
    }
    topic.delete().await?;

    Ok(redirect!(library::index))
}
