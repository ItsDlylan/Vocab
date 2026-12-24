use laravel::config::Section;

/// Minutes until a word returns, indexed by level. Recalling a word moves it up a
/// level; missing it sends it back to level 0 to be relearned.
pub const INTERVALS: [i64; 8] = [
    10,
    1440,
    3 * 1440,
    7 * 1440,
    14 * 1440,
    30 * 1440,
    60 * 1440,
    120 * 1440,
];

/// A new word that won't stick gives up its place among those being learned after this long.
pub const LEARNING_DAYS: i64 = 3;

/// A word counts as learned once it is recalled unaided after a gap this long.
pub const LEARNED_DAYS: i64 = 14;

#[derive(Debug, Clone, Section)]
pub struct Vocab {
    /// Decides when a new day starts, for the daily counts.
    #[env("VOCAB_TIMEZONE", default = "America/Chicago")]
    pub timezone: String,

    /// New words learned at once. Another joins when one is recalled on a later day.
    #[env("VOCAB_LEARNING", default = 3)]
    pub learning: u64,

    /// New words also wait while today's answers plus the reviews due within a day reach this.
    #[env("VOCAB_MAX_CARDS", default = 30)]
    pub max_cards: u64,

    /// For servers that lose their disk: keep a copy of the SQLite file in the default storage disk.
    #[env("VOCAB_SNAPSHOT", default = false)]
    pub snapshot: bool,

    #[env("DATABASE_URL", default = "")]
    pub database_url: String,
}

pub fn vocab() -> Vocab {
    laravel::config().section::<Vocab>().clone()
}
