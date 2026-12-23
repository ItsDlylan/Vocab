<?php

return [
    // Decides when a new day starts, for the daily word limit and the streak.
    'timezone' => env('VOCAB_TIMEZONE', 'America/Chicago'),

    // New words introduced per day before the app says you are caught up.
    'new_per_day' => (int) env('VOCAB_NEW_PER_DAY', 5),

    // Minutes until a word returns, indexed by level. Knowing a word moves it
    // up a level; missing it sends it back to level 0.
    'intervals' => [10, 1440, 3 * 1440, 7 * 1440, 14 * 1440, 30 * 1440],

    // From this level up, a word counts as learned.
    'learned_level' => 3,
];
