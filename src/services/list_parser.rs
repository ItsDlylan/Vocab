//! Reads the Markdown vocabulary lists that the Grok bot writes:
//!
//! ```text
//! **Topic: 10 terms for something**
//! **Category**
//! - **Term**: Definition.
//!   `Prompt:` "Example prompt."
//!   `Source:` [Title](https://example.com)
//! ```

use std::sync::LazyLock;

use regex::Regex;

macro_rules! pattern {
    ($name:ident, $pattern:literal) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($pattern).expect("a valid pattern"));
    };
}

pattern!(TERM, r"^[-*•]\s+\*\*(.+?)\*\*\s*:?\s*(.*)$");
pattern!(BOLD_HEADING, r"^(?:#+\s*)?\*\*(.+?)\*\*:?$");
pattern!(HEADING, r"^#+\s*(.+)$");
pattern!(COUNT, r"(?i):\s*\d+\s+(terms|words|phrases)\b.*$");
pattern!(DETAIL, r"(?i)^`?(Instead of|Prompt|Source):?`?:?\s*(.+)$");
pattern!(QUOTED, r#"^["“](.*)["”]$"#);
pattern!(LINK, r"^\[(.+)\]\((https?://\S+)\)$");

#[derive(Debug, Default, PartialEq)]
pub struct List {
    pub topic: Option<String>,
    pub terms: Vec<ListedTerm>,
}

#[derive(Debug, Default, PartialEq)]
pub struct ListedTerm {
    pub term: String,
    pub category: Option<String>,
    pub definition: String,
    pub prompt: Option<String>,
    pub weak_prompt: Option<String>,
    pub source_title: Option<String>,
    pub source_url: Option<String>,
}

pub fn parse(markdown: &str) -> List {
    let mut list = List::default();
    let mut category = None;

    for line in markdown.lines().map(str::trim) {
        if let Some(found) = TERM.captures(line) {
            list.terms.push(ListedTerm {
                term: found[1].trim().trim_end_matches(':').to_owned(),
                category: category.clone(),
                definition: found[2].trim().to_owned(),
                ..ListedTerm::default()
            });
        } else if let Some(found) = BOLD_HEADING.captures(line).or_else(|| HEADING.captures(line)) {
            // The first heading names the list; later ones name categories.
            if list.topic.is_none() && list.terms.is_empty() {
                list.topic = Some(COUNT.replace(&found[1], "").trim().to_owned());
            } else {
                category = Some(found[1].trim().to_owned());
            }
        } else if let (Some(term), Some(found)) = (list.terms.last_mut(), DETAIL.captures(line)) {
            let value = found[2].trim();
            match found[1].to_lowercase().as_str() {
                "prompt" => term.prompt = Some(unquote(value)),
                "instead of" => term.weak_prompt = Some(unquote(value)),
                _ => (term.source_title, term.source_url) = source(value),
            }
        }
    }

    list
}

fn unquote(text: &str) -> String {
    QUOTED.replace(text, "$1").into_owned()
}

fn source(text: &str) -> (Option<String>, Option<String>) {
    match LINK.captures(text) {
        Some(link) => (Some(link[1].to_owned()), Some(link[2].to_owned())),
        None => (Some(text.to_owned()), None),
    }
}
