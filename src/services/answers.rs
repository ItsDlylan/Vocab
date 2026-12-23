//! Decides whether a typed answer names the term.

use crate::models::{Review, Term};

/// Longer answers are descriptions, not names.
const MAX_WORDS: usize = 6;

pub fn check(term: &Term, answer: &str) -> &'static str {
    let right = std::iter::once(&term.term).chain(term.accepted());

    if names(answer, right) {
        Review::CORRECT
    } else if names(answer, term.alternatives()) {
        Review::ALTERNATIVE
    } else {
        Review::MISS
    }
}

pub fn names<'a>(answer: &str, forms: impl IntoIterator<Item = &'a String>) -> bool {
    let said = plain(answer);
    if said.is_empty() || said.split(' ').count() > MAX_WORDS {
        return false;
    }

    // "use a trim sheet" names it; so does "trimsheet" or a small slip.
    forms.into_iter().any(|form| {
        let form = plain(form);
        format!(" {said} ").contains(&format!(" {form} ")) || close(&said.replace(' ', ""), &form.replace(' ', ""))
    })
}

fn close(said: &str, form: &str) -> bool {
    let slips = match form.len() {
        0..5 => 0,
        5..9 => 1,
        _ => 2,
    };

    said == form || said.strip_suffix('s') == Some(form) || strsim::levenshtein(said, form) <= slips
}

/// Lowercase ASCII words with single spaces between them.
fn plain(text: &str) -> String {
    deunicode::deunicode(text)
        .to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
