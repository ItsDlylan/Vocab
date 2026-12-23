<?php

return [
    // Decides when a new day starts, for the daily limits and counts.
    'timezone' => env('VOCAB_TIMEZONE', 'America/Chicago'),

    // New words introduced per day before the app says you are caught up.
    'new_per_day' => (int) env('VOCAB_NEW_PER_DAY', 5),

    // New words also wait while today's answers plus the reviews due within a day reach this.
    'max_cards' => (int) env('VOCAB_MAX_CARDS', 30),

    // Minutes until a word returns, indexed by level. Recalling a word moves it
    // up a level; missing it sends it back to level 0 to be relearned.
    'intervals' => [10, 1440, 3 * 1440, 7 * 1440, 14 * 1440, 30 * 1440, 60 * 1440, 120 * 1440],

    // A word counts as learned once it is recalled unaided after a gap this long.
    'learned_days' => 14,
];
