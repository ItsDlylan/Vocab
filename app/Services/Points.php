<?php

namespace App\Services;

use App\Models\Term;
use App\Models\User;

/** Points for studying, and most of all for using words. They never go down. */
class Points
{
    public const REVIEW = 10;

    public const PRACTICE = 15;

    /** The first test of a word on Claude. */
    public const TRIAL = 20;

    /** Once per word per day. */
    public const REAL_USE = 50;

    public function award(Term $term, int $points): void
    {
        User::whereKey($term->user_id)->increment('points', $points);
    }

    /** @return array{total: int, level: int, into: int, needed: int} Level 2 takes 100 points, level 3 another 200, and so on. */
    public function status(User $user): array
    {
        $total = (int) User::whereKey($user->id)->value('points');
        for ($level = 1, $into = $total; $into >= $level * 100; $level++) {
            $into -= $level * 100;
        }

        return ['total' => $total, 'level' => $level, 'into' => $into, 'needed' => $level * 100];
    }
}
