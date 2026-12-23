//! Points for things that show learning. Clicking, watching and guessing earn nothing.

use crate::models::{Term, User};

/// Recalling a due word unaided, a day or more after the last time.
pub const RECALL: i64 = 10;

/// Using a word in a real prompt when Vocab hadn't just shown it. Once per word per day.
pub const REAL_USE: i64 = 50;

pub async fn award(term: &Term, points: i64) -> laravel::Result<()> {
    User::query()
        .filter(User::id.eq(term.user_id))
        .increment(User::points, points)
        .await?;

    Ok(())
}

pub async fn total(user: &User) -> laravel::Result<i64> {
    Ok(User::query()
        .filter(User::id.eq(user.id))
        .value(User::points)
        .await?
        .unwrap_or(0))
}
