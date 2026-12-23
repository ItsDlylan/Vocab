use laravel::console::{Console, command};

use crate::models::{Term, User};
use crate::services::term_inbox;

/// Send a deck from database/data to the inbox, such as "creative".
#[command("vocab:add")]
pub async fn add_deck(
    /// The deck's name.
    deck: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let items =
        term_inbox::deck(&deck).ok_or_else(|| laravel::Error::msg(format!("There is no deck named `{deck}`.")))?;
    let user = User::query().first_or_fail().await?;
    let result = term_inbox::add(&user, items, None, "deck", Term::INBOX).await?;

    console.success(format!(
        "{} added to the inbox, {} already in the collection.",
        result.added.len(),
        result.duplicates.len()
    ));

    Ok(())
}
