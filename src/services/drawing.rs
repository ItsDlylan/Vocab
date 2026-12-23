//! A small, well-formed SVG that a browser can show in an <img> tag, where scripts and outside files are switched off.

use laravel::validation::{Field, RuleError, ValidationRule};

const MAX_BYTES: usize = 40_000;

pub struct Drawing;

impl Drawing {
    pub fn problem(svg: &str) -> Option<&'static str> {
        if svg.len() > MAX_BYTES {
            return Some("The :attribute must be SVG text under 40,000 characters.");
        }

        // roxmltree refuses doctypes unless they are switched on.
        let drawable = roxmltree::Document::parse(svg).is_ok_and(|document| {
            let root = document.root_element();
            root.has_tag_name(("http://www.w3.org/2000/svg", "svg")) && root.has_attribute("viewBox")
        });

        (!drawable).then_some(
            "The :attribute must be one well-formed <svg xmlns=\"http://www.w3.org/2000/svg\"> element with a viewBox and no doctype.",
        )
    }
}

impl ValidationRule for Drawing {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()).and_then(Self::problem) {
            Some(problem) => Err(field.reject(problem)),
            None => Ok(()),
        }
    }
}
