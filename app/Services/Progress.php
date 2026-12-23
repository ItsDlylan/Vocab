<?php

namespace App\Services;

use App\Models\Review;
use App\Models\Term;
use App\Models\TermUse;
use App\Models\User;
use Illuminate\Support\Collection;

/** What the answers and real prompts say about whether words are sticking. */
class Progress
{
    private const WEEKS = 8;

    /** Days since the last review, by group. */
    private const GAPS = ['1 to 2 days' => [1, 2], '3 to 6 days' => [3, 6], '7 to 13 days' => [7, 13], '14 days or more' => [14, PHP_INT_MAX]];

    /** @return array<string, mixed> */
    public function for(User $user): array
    {
        $terms = $user->terms()->active()->get();
        $reviews = Review::whereIn('term_id', $terms->modelKeys())->where('result', '!=', Review::ALTERNATIVE)->get();
        // First tries only: a retry ten minutes after a miss says nothing about memory.
        $tests = $reviews->where('gap_minutes', '>=', 1440)->where('level', '>', 0);

        return [
            'recall' => collect(self::GAPS)->map(fn ($range, $label) => [
                'label' => $label,
                ...$this->score($tests->filter(fn ($r) => intdiv($r->gap_minutes, 1440) >= $range[0] && intdiv($r->gap_minutes, 1440) <= $range[1])),
            ])->values(),
            'unseen' => $this->score($tests->where('cue', 'held')),
            'topics' => $terms->groupBy(fn (Term $t) => $t->topic ?? 'No topic')->sortKeys()->map(fn ($group, $topic) => [
                'topic' => $topic,
                'learned' => $group->where('held_days', '>=', config('vocab.learned_days'))->count(),
                'started' => $group->whereNotNull('level')->count(),
                'total' => $group->count(),
            ])->values(),
            'weeks' => $this->weeks($terms),
            'hardest' => $reviews->where('result', Review::MISS)->whereNotNull('level')->countBy('term_id')->sortDesc()->take(5)
                ->map(fn ($misses, $id) => [...$terms->find($id)->only(['id', 'term', 'topic']), 'misses' => $misses])->values(),
        ];
    }

    /** @return array{right: int, total: int} */
    private function score(Collection $reviews): array
    {
        return ['right' => $reviews->where('result', Review::CORRECT)->count(), 'total' => $reviews->count()];
    }

    private function weeks(Collection $terms): Collection
    {
        $zone = config('vocab.timezone');
        $first = now($zone)->startOfWeek()->subWeeks(self::WEEKS - 1);
        $uses = TermUse::whereIn('term_id', $terms->modelKeys())->where('source', TermUse::DETECTED)->where('created_at', '>=', $first->copy()->utc())->get()
            ->groupBy(fn (TermUse $use) => $use->created_at->setTimezone($zone)->startOfWeek()->toDateString());

        return collect(range(0, self::WEEKS - 1))->map(function (int $i) use ($first, $uses) {
            $week = $first->copy()->addWeeks($i)->toDateString();
            $found = $uses->get($week, collect());

            return [
                'week' => $week,
                'unprompted' => $found->where('unprompted', true)->unique('term_id')->count(),
                'prompted' => $found->where('unprompted', false)->unique('term_id')->count(),
            ];
        });
    }
}
