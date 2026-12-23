//! Images the Grok bot generates, one per term, kept as files in storage.

use laravel::model::update;
use laravel::{storage, url};

use crate::models::Term;

/// Where a client loads the image from. The name is random, so only someone shown the term can guess it.
pub fn address(name: &str) -> String {
    url::to(&format!("/images/{name}")).to_string()
}

pub fn path(name: &str) -> String {
    format!("images/{name}")
}

/// The extension that matches the file's contents, if it is an image we show.
pub fn extension(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, ..] => Some("png"),
        [0xFF, 0xD8, 0xFF, ..] => Some("jpg"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("webp"),
        _ => None,
    }
}

/// Replaces the term's image. A new name each time keeps browsers from showing the old one.
pub async fn save(term: &mut Term, bytes: &[u8], extension: &str) -> laravel::Result<()> {
    let name = format!("{}.{extension}", laravel::str::random(40));
    storage::put(&path(&name), bytes).await?;
    let old = term.image.clone();
    update!(term { image: name }).await?;

    match old {
        Some(old) => remove(&old).await,
        None => Ok(()),
    }
}

pub async fn remove(name: &str) -> laravel::Result<()> {
    storage::delete(&path(name)).await?;

    Ok(())
}
