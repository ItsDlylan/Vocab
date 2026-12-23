//! Days as the owner lives them, in `VOCAB_TIMEZONE`.

use laravel::prelude::*;
use laravel::time::{Timestamp, civil::Date};

use crate::config::vocab::vocab;

pub fn now() -> Timestamp {
    laravel::now().timestamp()
}

/// When today began.
pub fn today() -> laravel::Result<Timestamp> {
    start_of_day(now())
}

/// When the day around this moment began.
pub fn start_of_day(at: Timestamp) -> laravel::Result<Timestamp> {
    Ok(at.in_tz(&vocab().timezone)?.start_of_day()?.timestamp())
}

pub fn date(at: Timestamp) -> laravel::Result<Date> {
    Ok(at.in_tz(&vocab().timezone)?.date())
}

pub fn midnight(date: Date) -> laravel::Result<Timestamp> {
    Ok(date.in_tz(&vocab().timezone)?.timestamp())
}

/// The Monday of this date's week.
pub fn monday(date: Date) -> Date {
    date.minus(i64::from(date.weekday().to_monday_zero_offset()).days())
}
