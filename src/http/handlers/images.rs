use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use serde_json::{Value, json};

use crate::models::Term;
use crate::services::images;

pub const MAX_BYTES: usize = 4 * 1024 * 1024;

/// How long an upload link works.
pub const LINK_MINUTES: i64 = 30;

/// Takes the file as the request's body, the way `curl -T` sends it.
pub async fn store(Params(term): Params<i64>, request: Request) -> laravel::Result<Json<Value>> {
    let mut term = Term::find_or_fail(term).await?;
    let bytes = request.content().cloned().unwrap_or_default();
    let Some(extension) = images::extension(&bytes) else {
        laravel::abort!(422, "Send a PNG, JPEG or WebP file as the body.");
    };
    images::save(&mut term, &bytes, extension).await?;

    Ok(Json(json!({ "saved": term.term })))
}

pub async fn show(Params(name): Params<String>) -> laravel::Result<FileResponse> {
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '.') {
        laravel::abort!(404);
    }

    storage::response(&images::path(&name))
}
