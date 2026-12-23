pub mod account;
pub mod answers;
pub mod connections;
pub mod images;
pub mod library;
pub mod mcp;
pub mod menubar;
pub mod profile;
pub mod today;
pub mod topics;

use crate::models::{Term, User};

/// Stops the request if the term is someone else's.
fn own(user: &User, term: &Term) -> laravel::Result<()> {
    if term.user_id != user.id {
        laravel::abort!(403, "This action is unauthorized.");
    }

    Ok(())
}
