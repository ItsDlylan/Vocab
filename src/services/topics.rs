//! Topics by name. Some only exist as a label on terms; the ones the owner made or described also have a row.

use std::collections::HashMap;

use laravel::model::{create, update};

use crate::models::{Term, Topic, User, WordRequest, squish};

/// Every topic name by its lowercased form, so "website ui" finds "Website UI".
pub async fn names(user: &User) -> laravel::Result<HashMap<String, String>> {
    let labels = user
        .terms()
        .filter(Term::topic.is_not_null())
        .pluck(Term::topic)
        .await?;
    let made = user.topics().pluck(Topic::name).await?;

    // Made topics come last, so their spelling wins.
    Ok(labels
        .into_iter()
        .flatten()
        .chain(made)
        .map(|name| (Term::key_for(&name), name))
        .collect())
}

pub async fn sorted_names(user: &User) -> laravel::Result<Vec<String>> {
    let mut names: Vec<String> = names(user).await?.into_values().collect();
    names.sort();

    Ok(names)
}

pub async fn find(user: &User, name: &str) -> laravel::Result<Option<Topic>> {
    user.topics().filter(Topic::key.eq(Term::key_for(name))).first().await
}

/// What to save about a topic besides its name.
pub struct Brief {
    pub goal: Option<String>,
    pub covers: Option<String>,
}

/// Rename and describe a topic. Using the name of another one merges the two, and keeps the other's description.
/// Returns the name it ended up with.
pub async fn change(user: &User, from: Option<&str>, to: &str, brief: Brief) -> laravel::Result<String> {
    let to = squish(to);
    let (from_key, to_key) = (from.map(Term::key_for), Term::key_for(&to));
    let other = match from_key.as_ref() == Some(&to_key) {
        true => None,
        false => names(user).await?.remove(&to_key),
    };
    let row = match from {
        Some(from) => find(user, from).await?,
        None => None,
    };

    match (&other, row) {
        (Some(_), Some(row)) => row.delete().await?,
        (Some(_), None) => {}
        (None, Some(mut row)) => {
            update!(row {
                name: &to,
                key: to_key,
                goal: brief.goal,
                covers: brief.covers
            })
            .await?;
        }
        (None, None) if brief.goal.is_some() || brief.covers.is_some() => {
            create!(Topic {
                user_id: user.id,
                name: &to,
                key: to_key,
                goal: brief.goal,
                covers: brief.covers
            })
            .await?;
        }
        (None, None) => {}
    }

    let name = other.unwrap_or(to);
    let labelled = match from {
        Some(from) => Term::topic.eq(from),
        None => Term::topic.is_null(),
    };
    update!(user.terms().filter(labelled) { topic: &name }).await?;
    if let Some(from) = from {
        // Words still on their way should land under the new name.
        update!(user.word_requests().filter(WordRequest::topic.eq(from)) { topic: &name }).await?;
    }

    Ok(name)
}
