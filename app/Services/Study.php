<?php

namespace App\Services;

use App\Models\Review;
use App\Models\Term;
use App\Models\TermUse;
use App\Models\User;
use Carbon\CarbonImmutable;
use Illuminate\Support\Collection;
use Illuminate\Support\Str;

/** Picks what to study, checks answers and schedules the next review. */
class Study
{
    /** Prompts to write per day before the app stops offering. */
    private const WRITE_PER_DAY = 3;

    public function __construct(
        private GrokBot $grok,
        private Suggestions $suggestions,
        private Points $points,
        private AnswerChecker $checker,
    ) {}

    /**
     * Everything a study screen needs.
     *
     * @param  bool  $extra  Ignore the limits on new words.
     * @return array<string, mixed>
     */
    public function snapshot(User $user, bool $extra = false): array
    {
        $active = fn () => $user->terms()->active();
        $card = $this->card($user, $extra);

        return [
            'card' => $card,
            'due' => $active()->where('due_at', '<=', now())->count(),
            'learned' => $active()->learned()->count(),
            'started' => $active()->whereNotNull('level')->count(),
            'total' => $active()->count(),
            'inbox' => $user->terms()->where('status', Term::INBOX)->count(),
            'used_days' => $this->usedDays($user),
            'next_due' => $active()->whereNotNull('level')->orderBy('due_at')->first()?->due_at?->toIso8601String(),
            'paused' => $this->load($user) >= config('vocab.max_cards'),
            'points' => $this->points->total($user),
            'grok' => $this->grok->status($user),
            // These name words, so they wait until no card is asking for one.
            'recent' => $card ? [] : $this->recent($user),
            'suggestion' => $card ? null : $this->suggestions->current($user),
            'round' => $card ? null : $this->round($user),
        ];
    }

    /**
     * Check a typed answer and schedule the word before anything is revealed.
     *
     * @param  bool  $hinted  Whether this is the second try, after a hint.
     * @return array<string, mixed>
     */
    public function answer(Term $term, ?string $answer, bool $hinted = false): array
    {
        $cue = $this->cue($term)['kind'];
        $level = $term->level;
        $gap = $term->reviewed_at ? (int) $term->reviewed_at->diffInMinutes(now()) : null;
        $result = filled($answer) ? $this->checker->check($term, $answer) : Review::MISS;
        $log = fn (string $result) => $term->reviews()->create([
            'cue' => $cue, 'answer' => Str::limit((string) $answer, 197) ?: null, 'result' => $result, 'level' => $level, 'gap_minutes' => $gap,
        ]);

        if ($result === Review::ALTERNATIVE && ! $hinted) {
            $log($result);

            return ['result' => $result, 'hint' => Str::upper(Str::substr($term->term, 0, 1)), 'words' => str_word_count($term->term, 0, '-0..9')];
        }
        if ($result !== Review::CORRECT) {
            $result = Review::MISS;
        } elseif ($hinted) {
            $result = Review::HINTED;
        }

        $earned = 0;
        if ($this->schedule($term, $result, $gap)) {
            $log($result);
            // A retry minutes after seeing the answer isn't recall.
            if ($result === Review::CORRECT && $level >= 1) {
                $this->points->award($term, $earned = Points::RECALL);
            }
        }

        return [
            'result' => $result,
            'first' => $level === null,
            'earned' => $earned,
            'term' => $term->refresh()->reveal(),
            'next_due' => $term->due_at->toIso8601String(),
            'mixed_up' => $result === Review::MISS && filled($answer) ? $this->mixedUp($term, $answer) : null,
            'write' => $result !== Review::MISS && $this->writtenToday($term->user) < self::WRITE_PER_DAY,
        ];
    }

    /** Keep a prompt written while studying, unless it is a resent copy. */
    public function practice(Term $term, string $body): void
    {
        $term->uses()->firstOrCreate(['kind' => TermUse::PRACTICE, 'body' => $body]);
    }

    /** Record a use the owner told us about. It earns nothing, because nothing checked it. */
    public function reportUse(Term $term, ?string $body = null): TermUse
    {
        // Sending a suggested prompt settles that suggestion.
        if (filled($body)) {
            $term->suggestions()->whereNull('used_at')->where('prompt', $body)->update(['used_at' => now()]);
        }

        return $term->uses()->create(['kind' => TermUse::REAL, 'source' => TermUse::REPORTED, 'body' => $body]);
    }

    /**
     * Record a word found in a real prompt, once per word per day. Only the word and the time arrive here.
     *
     * @param  bool  $prompted  Whether the Mac knows of a recent reminder, such as /sharpen.
     */
    public function detectUse(Term $term, CarbonImmutable $at, bool $prompted): ?TermUse
    {
        $day = $at->setTimezone(config('vocab.timezone'))->startOfDay()->utc();
        $sameDay = $term->uses()->where('source', TermUse::DETECTED)->whereBetween('created_at', [$day, $day->addDay()->subSecond()]);
        if ($sameDay->exists()) {
            return null;
        }

        $before = [$at->subDay(), $at];
        $reminded = $prompted
            || $term->reviews()->whereBetween('created_at', $before)->exists()
            || $term->suggestions()->whereBetween('created_at', $before)->exists()
            || $term->uses()->whereIn('kind', [TermUse::PRACTICE, TermUse::STEER])->whereBetween('created_at', $before)->exists();

        $use = $term->uses()->make(['kind' => TermUse::REAL, 'source' => TermUse::DETECTED, 'unprompted' => ! $reminded]);
        $use->forceFill(['created_at' => $at, 'updated_at' => $at])->save();
        if (! $reminded) {
            $this->points->award($term, Points::REAL_USE);
        }

        return $use;
    }

    /** How many of the last 30 days had a real use. Missing a day costs nothing. */
    public function usedDays(User $user): int
    {
        return TermUse::where('kind', TermUse::REAL)
            ->whereIn('term_id', $user->terms()->select('id'))
            ->where('created_at', '>=', $this->today()->subDays(29))
            ->pluck('created_at')
            ->map(fn ($at) => $at->setTimezone(config('vocab.timezone'))->toDateString())
            ->unique()
            ->count();
    }

    public function today(): CarbonImmutable
    {
        return CarbonImmutable::today(config('vocab.timezone'))->utc();
    }

    /** @return bool False if the card was no longer due, so a repeat can't count twice. */
    private function schedule(Term $term, string $result, ?int $gap): bool
    {
        $intervals = config('vocab.intervals');
        $level = $term->level;
        [$next, $resume] = match ($result) {
            // Relearn first, then pick up one step below where it was lost.
            Review::MISS => [0, $level > 2 ? $level - 1 : $term->resume_level],
            // Needing a hint repeats the same wait.
            Review::HINTED => [$level ?? 1, $term->resume_level],
            default => match (true) {
                $level === null => [2, null], // Already knew it.
                $level === 0 => [1, $term->resume_level],
                default => [min($term->resume_level ?? $level + 1, count($intervals) - 1), null],
            },
        };

        return (bool) Term::whereKey($term->id)
            ->where(fn ($q) => $q->whereNull('due_at')->orWhere('due_at', '<=', now()))
            ->update([
                'level' => $next,
                'resume_level' => $resume,
                'held_days' => match ($result) {
                    Review::MISS => 0,
                    Review::HINTED => $term->held_days,
                    default => max($term->held_days, intdiv($gap ?? 0, 1440)),
                },
                'due_at' => now()->addMinutes($intervals[$next]),
                'introduced_at' => $term->introduced_at ?? now(),
                'reviewed_at' => now(),
            ]);
    }

    /** @return array<string, mixed>|null The question only. The word itself stays on the server until it is answered. */
    private function card(User $user, bool $extra): ?array
    {
        $term = $user->terms()->active()->where('due_at', '<=', now())->orderBy('due_at')->orderBy('id')->first()
            ?? $this->nextNew($user, $extra);

        return $term ? ['id' => $term->id, 'topic' => $term->topic, 'is_new' => $term->level === null, 'cue' => $this->cue($term)] : null;
    }

    /**
     * What to answer from. It changes between reviews, so one sentence can't become the thing you memorize.
     *
     * @return array{kind: string, text: string}
     */
    private function cue(Term $term): array
    {
        $cues = array_filter(['situation' => $term->situations[0] ?? null, 'vague' => $term->weak_prompt]);
        $held = $term->situations[1] ?? null;
        $reviews = $term->reviews()->where('result', '!=', Review::ALTERNATIVE)->pluck('cue');

        if ($held && $reviews->contains('held')) {
            $cues['held'] = $held;
        } elseif ($held && $term->level !== null && config('vocab.intervals')[$term->level] >= config('vocab.learned_days') * 1440) {
            // A problem never seen before shows whether the word works outside its cards.
            return ['kind' => 'held', 'text' => $held];
        }
        $cues = $cues ?: ['meaning' => $term->definition];
        $kind = array_keys($cues)[$reviews->count() % count($cues)];

        return ['kind' => $kind, 'text' => $cues[$kind]];
    }

    private function nextNew(User $user, bool $extra): ?Term
    {
        $introduced = $user->terms()->where('introduced_at', '>=', $this->today())->count();

        if (! $extra && ($introduced >= config('vocab.new_per_day') || $this->load($user) >= config('vocab.max_cards'))) {
            return null;
        }

        // Words you were sent come before the starter deck.
        return $user->terms()->active()->whereNull('level')
            ->orderByRaw("CASE WHEN origin = 'starter' THEN 1 ELSE 0 END")
            ->orderBy('id')
            ->first();
    }

    /** Cards answered today plus those due within a day. */
    private function load(User $user): int
    {
        $answered = Review::whereIn('term_id', $user->terms()->select('id'))
            ->where('created_at', '>=', $this->today())->where('result', '!=', Review::ALTERNATIVE)->count();

        return $answered + $user->terms()->active()->where('due_at', '<=', now()->addDay())->count();
    }

    /** @return array{term: string, definition: string}|null The studied word they named instead, to show the difference. */
    private function mixedUp(Term $term, string $answer): ?array
    {
        return $term->user->terms()->active()->whereKeyNot($term->id)->whereNotNull('level')->get()
            ->first(fn (Term $other) => $this->checker->names($answer, [$other->term]))
            ?->only(['term', 'definition']);
    }

    private function writtenToday(User $user): int
    {
        return TermUse::where('kind', TermUse::PRACTICE)->whereIn('term_id', $user->terms()->select('id'))
            ->where('created_at', '>=', $this->today())->count();
    }

    /** @return array<string, mixed>|null Today's word to steer Claude with: one already recalled, steered with least. */
    private function round(User $user): ?array
    {
        $steered = fn ($q) => $q->where('kind', TermUse::STEER);
        if ($user->terms()->whereHas('uses', fn ($q) => $steered($q)->where('created_at', '>=', $this->today()))->exists()) {
            return null;
        }

        return $user->terms()->active()->where('level', '>=', 2)->whereNotNull('weak_prompt')
            ->withCount(['uses as rounds' => $steered])
            ->orderBy('rounds')->latest('reviewed_at')->latest('id')
            ->first()?->reveal();
    }

    private function recent(User $user): Collection
    {
        return $user->terms()->active()->whereNotNull('reviewed_at')->with('trials')
            ->latest('reviewed_at')->latest('id')
            ->limit(8)
            ->get()
            ->map(fn (Term $t) => $t->reveal());
    }
}
