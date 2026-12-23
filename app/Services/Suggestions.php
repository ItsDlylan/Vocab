<?php

namespace App\Services;

use App\Models\Suggestion;
use App\Models\Term;
use App\Models\User;
use Illuminate\Support\Collection;

/** Places to use a term, found by the Claude Code on the owner's Mac. */
class Suggestions
{
    /** Terms offered to one daily check. */
    private const CANDIDATES = 8;

    /** After a term gets a suggestion, the daily check leaves it alone this long. */
    private const REST_DAYS = 14;

    /** @return Collection<int, array<string, mixed>> The terms studied last, for the daily check to look for. */
    public function candidates(User $user): Collection
    {
        return $user->terms()->active()->whereNotNull('reviewed_at')
            ->whereDoesntHave('suggestions', fn ($q) => $q->where('created_at', '>', now()->subDays(self::REST_DAYS)))
            ->latest('reviewed_at')->latest('id')
            ->limit(self::CANDIDATES)
            ->get()
            ->map(fn (Term $t) => $t->only(['id', 'term', 'definition', 'prompt']));
    }

    /** @return array<string, mixed>|null The latest daily find, until it is used or a day old. */
    public function current(User $user): ?array
    {
        $found = Suggestion::with('term')
            ->whereIn('term_id', $user->terms()->active()->select('id'))
            ->where('origin', Suggestion::DAILY)
            ->where('created_at', '>', now()->subDay())
            ->latest('id')
            ->first();

        if (! $found || $found->used_at) {
            return null;
        }

        return [...$found->only(['id', 'term_id', 'project', 'place', 'why', 'prompt']), 'term' => $found->term->term];
    }
}
