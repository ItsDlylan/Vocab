//! What the answers and real prompts say about whether words are sticking.

use std::collections::{BTreeMap, HashMap, HashSet};

use laravel::prelude::*;
use serde_json::{Value, json};

use super::days;
use crate::config::vocab::LEARNED_DAYS;
use crate::models::{Review, Term, TermUse, User};

const WEEKS: i64 = 8;

/// Days since the last review, by group.
const GAPS: [(&str, i64, i64); 4] = [
    ("1 to 2 days", 1, 2),
    ("3 to 6 days", 3, 6),
    ("7 to 13 days", 7, 13),
    ("14 days or more", 14, i64::MAX),
];

pub async fn of(user: &User) -> laravel::Result<Value> {
    let terms = user.terms().filter(Term::is_active()).get().await?;
    let reviews = Review::query()
        .filter(Review::term_id.is_in(terms.keys()) & Review::result.ne(Review::ALTERNATIVE))
        .get()
        .await?;
    // First tries only: a retry ten minutes after a miss says nothing about memory.
    let tests: Vec<(&Review, i64)> = reviews
        .iter()
        .filter(|review| review.level > Some(0))
        .filter_map(|review| review.gap_minutes.map(|gap| (review, gap / 1440)))
        .filter(|(_, gap)| *gap >= 1)
        .collect();

    let recall = GAPS.map(|(label, from, to)| {
        let (right, total) = score(
            tests
                .iter()
                .filter(|(_, gap)| (from..=to).contains(gap))
                .map(|(review, _)| *review),
        );
        json!({ "label": label, "right": right, "total": total })
    });
    let (right, total) = score(
        tests
            .iter()
            .map(|(review, _)| *review)
            .filter(|review| review.cue == "held"),
    );

    Ok(json!({
        "recall": recall,
        "unseen": { "right": right, "total": total },
        "topics": topics(&terms),
        "weeks": weeks(&terms).await?,
        "hardest": hardest(&terms, &reviews),
    }))
}

fn score<'a>(reviews: impl Iterator<Item = &'a Review>) -> (usize, usize) {
    reviews.fold((0, 0), |(right, total), review| {
        (right + usize::from(review.result == Review::CORRECT), total + 1)
    })
}

fn topics(terms: &[Term]) -> Vec<Value> {
    let mut topics: BTreeMap<&str, Vec<&Term>> = BTreeMap::new();
    for term in terms {
        topics
            .entry(term.topic.as_deref().unwrap_or("No topic"))
            .or_default()
            .push(term);
    }

    topics
        .into_iter()
        .map(|(topic, terms)| {
            json!({
                "topic": topic,
                "learned": terms.iter().filter(|t| t.held_days >= LEARNED_DAYS).count(),
                "started": terms.iter().filter(|t| t.level.is_some()).count(),
                "total": terms.len(),
            })
        })
        .collect()
}

fn hardest(terms: &[Term], reviews: &[Review]) -> Vec<Value> {
    let mut misses: HashMap<i64, usize> = HashMap::new();
    for review in reviews.iter().filter(|r| r.result == Review::MISS && r.level.is_some()) {
        *misses.entry(review.term_id).or_default() += 1;
    }
    let mut missed: Vec<_> = terms
        .iter()
        .filter_map(|term| misses.get(&term.id).map(|count| (term, *count)))
        .collect();
    missed.sort_by_key(|(_, count)| std::cmp::Reverse(*count));

    missed
        .into_iter()
        .take(5)
        .map(|(term, misses)| json!({ "id": term.id, "term": term.term, "topic": term.topic, "misses": misses }))
        .collect()
}

async fn weeks(terms: &[Term]) -> laravel::Result<Vec<Value>> {
    let first = days::monday(days::date(days::now())?).minus((WEEKS - 1).weeks());
    let uses = TermUse::query()
        .filter(TermUse::term_id.is_in(terms.keys()) & TermUse::source.eq(TermUse::DETECTED))
        .filter(TermUse::created_at.ge(days::midnight(first)?))
        .get()
        .await?;
    let mut found: HashMap<_, HashSet<i64>> = HashMap::new();
    for found_use in &uses {
        let week = days::monday(days::date(found_use.created_at)?);
        found
            .entry((week, found_use.unprompted))
            .or_default()
            .insert(found_use.term_id);
    }

    Ok((0..WEEKS)
        .map(|index| {
            let week = first.plus(index.weeks());
            let count = |unprompted| found.get(&(week, unprompted)).map_or(0, HashSet::len);
            json!({ "week": week, "unprompted": count(true), "prompted": count(false) })
        })
        .collect())
}
