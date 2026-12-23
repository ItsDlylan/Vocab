<?php

namespace App\Services;

use App\Models\Term;
use App\Models\User;

/** Points for things that show learning. Clicking, watching and guessing earn nothing. */
class Points
{
    /** Recalling a due word unaided, a day or more after the last time. */
    public const RECALL = 10;

    /** Using a word in a real prompt when Vocab hadn't just shown it. Once per word per day. */
    public const REAL_USE = 50;

    public function award(Term $term, int $points): void
    {
        User::whereKey($term->user_id)->increment('points', $points);
    }

    public function total(User $user): int
    {
        return (int) User::whereKey($user->id)->value('points');
    }
}
