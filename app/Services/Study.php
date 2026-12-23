<?php

namespace App\Services;

use App\Models\Term;
use App\Models\TermUse;
use App\Models\User;
use Carbon\CarbonImmutable;
use Illuminate\Support\Collection;

/** Picks what to study, records answers and counts progress. */
class Study
{
    public function __construct(private GrokBot $grok, private Suggestions $suggestions, private Points $points) {}

    /**
     * Everything a study screen needs.
     *
     * @param  bool  $extra  Ignore the daily limit on new words.
     * @return array<string, mixed>
     */
    public function snapshot(User $user, bool $extra = false): array
    {
        $active = fn () => $user->terms()->active();

        return [
            'card' => $this->card($user, $extra),
            'learned' => $active()->learned()->count(),
            'started' => $active()->whereNotNull('level')->count(),
            'total' => $active()->count(),
            'inbox' => $user->terms()->where('status', Term::INBOX)->count(),
            'streak' => $this->streak($user),
            'next_due' => $active()->whereNotNull('level')->orderBy('due_at')->first()?->due_at?->toIso8601String(),
            'recent' => $this->recent($user),
            'grok' => $this->grok->status($user),
            'points' => $this->points->status($user),
            'suggestion' => $this->suggestions->current($user),
        ];
    }

    /** Record an answer. A repeat, such as a retry or the same card left open elsewhere, doesn't count again. */
    public function review(Term $term, bool $knew, ?string $practice = null): void
    {
        $intervals = config('vocab.intervals');
        $level = match (true) {
            ! $knew => 0,
            $term->level === null => 1,
            default => min($term->level + 1, count($intervals) - 1),
        };

        // One query, so two answers arriving together can't both count.
        $counted = Term::whereKey($term->id)
            ->where(fn ($q) => $q->whereNull('due_at')->orWhere('due_at', '<=', now()))
            ->update([
                'level' => $level,
                'due_at' => now()->addMinutes($intervals[$level]),
                'introduced_at' => $term->introduced_at ?? now(),
                'reviewed_at' => now(),
            ]);
        $term->refresh();
        if ($counted) {
            $this->points->award($term, Points::REVIEW);
        }

        // Keep a prompt written on a stale card, but not a resent copy.
        $resent = fn () => $term->uses()->where(['kind' => TermUse::PRACTICE, 'body' => $practice])->exists();
        if (filled($practice) && ($counted || ! $resent())) {
            $this->logUse($term, TermUse::PRACTICE, $practice);
            $this->points->award($term, Points::PRACTICE);
        }
    }

    public function logUse(Term $term, string $kind, ?string $body = null): TermUse
    {
        if ($kind === TermUse::REAL && ! $term->uses()->where('kind', $kind)->where('created_at', '>=', $this->today())->exists()) {
            $this->points->award($term, Points::REAL_USE);
        }

        // Sending a suggested prompt settles that suggestion.
        if ($kind === TermUse::REAL && filled($body)) {
            $term->suggestions()->whereNull('used_at')->where('prompt', $body)->update(['used_at' => now()]);
        }

        return $term->uses()->create(['kind' => $kind, 'body' => $body]);
    }

    /** Days in a row with a word used for real. Today still counts as open until it ends. */
    public function streak(User $user): int
    {
        $days = TermUse::where('kind', TermUse::REAL)
            ->whereIn('term_id', $user->terms()->select('id'))
            ->latest()
            ->pluck('created_at')
            ->map(fn ($at) => $at->setTimezone(config('vocab.timezone'))->toDateString())
            ->unique()
            ->flip();

        $day = CarbonImmutable::now(config('vocab.timezone'));
        if (! $days->has($day->toDateString())) {
            $day = $day->subDay();
        }

        for ($streak = 0; $days->has($day->toDateString()); $day = $day->subDay()) {
            $streak++;
        }

        return $streak;
    }

    /** @return array<string, mixed>|null */
    private function card(User $user, bool $extra): ?array
    {
        $term = $user->terms()->active()->where('due_at', '<=', now())->orderBy('due_at')->orderBy('id')->first()
            ?? $this->nextNew($user, $extra);

        if (! $term) {
            return null;
        }

        // Every other review flips the card: see the meaning, name the term.
        $choices = $term->level !== null && $term->level % 2 === 1 ? $this->choices($user, $term) : [];

        return [
            ...$term->only(['id', 'term', 'topic', 'category', 'definition', 'effect', 'trial', 'weak_prompt', 'prompt', 'source_title', 'source_url']),
            'mode' => match (true) {
                $term->level === null => 'new',
                $choices !== [] => 'name',
                default => 'recall',
            },
            'choices' => $choices,
        ];
    }

    private function nextNew(User $user, bool $extra): ?Term
    {
        $introduced = $user->terms()->where('introduced_at', '>=', $this->today())->count();

        if (! $extra && $introduced >= config('vocab.new_per_day')) {
            return null;
        }

        // Words you were sent come before the starter deck.
        return $user->terms()->active()->whereNull('level')
            ->orderByRaw("CASE WHEN origin = 'starter' THEN 1 ELSE 0 END")
            ->orderBy('id')
            ->first();
    }

    /** @return list<string> Four terms including the right one, or none if there are too few. */
    private function choices(User $user, Term $term): array
    {
        $others = $user->terms()->active()->whereKeyNot($term->id)
            ->orderByRaw('CASE WHEN topic = ? THEN 0 ELSE 1 END', [$term->topic])
            ->inRandomOrder()
            ->limit(3)
            ->pluck('term');

        return $others->count() < 3 ? [] : $others->push($term->term)->shuffle()->values()->all();
    }

    private function recent(User $user): Collection
    {
        return $user->terms()->active()->whereNotNull('reviewed_at')
            ->withExists(['uses as used_today' => fn ($q) => $q
                ->where('kind', TermUse::REAL)->where('created_at', '>=', $this->today())])
            ->latest('reviewed_at')->latest('id')
            ->limit(6)
            ->get()
            ->map(fn (Term $t) => [...$t->only(['id', 'term']), 'used_today' => (bool) $t->used_today]);
    }

    private function today(): CarbonImmutable
    {
        return CarbonImmutable::today(config('vocab.timezone'))->utc();
    }
}
