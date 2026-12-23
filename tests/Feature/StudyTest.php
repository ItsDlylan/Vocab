<?php

namespace Tests\Feature;

use App\Models\Term;
use App\Models\TermUse;
use App\Models\User;
use App\Rules\Drawing;
use App\Services\AnswerChecker;
use App\Services\Points;
use App\Services\Progress;
use App\Services\Study;
use App\Services\TermInbox;
use Carbon\CarbonImmutable;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Carbon;
use Illuminate\Support\Facades\Validator;
use Tests\TestCase;

class StudyTest extends TestCase
{
    use RefreshDatabase;

    private User $user;

    private Study $study;

    protected function setUp(): void
    {
        parent::setUp();
        Carbon::setTestNow('2026-12-22 18:00:00'); // Noon in Chicago.
        $this->user = User::factory()->create();
        $this->study = app(Study::class);
        app(TermInbox::class)->addStarterDeck($this->user);
    }

    private function current(bool $extra = false): ?Term
    {
        $card = $this->study->snapshot($this->user, $extra)['card'];

        return $card ? Term::find($card['id']) : null;
    }

    private function term(string $name): Term
    {
        return $this->user->terms()->where('term', $name)->sole();
    }

    private function points(): int
    {
        return app(Points::class)->total($this->user);
    }

    /** Teach the word, then answer correctly on each due date until it reaches this level. */
    private function climb(Term $term, int $level): void
    {
        if ($term->fresh()->level === null) {
            $this->study->answer($term->fresh(), null);
        }
        for ($i = 0; $i < 10; $i++) {
            Carbon::setTestNow($term->fresh()->due_at);
            if ($term->fresh()->level === $level) {
                return;
            }
            $this->study->answer($term->fresh(), $term->term);
        }
        $this->fail("{$term->term} never reached level $level.");
    }

    public function test_every_word_in_the_decks_can_be_answered_and_never_gives_itself_away(): void
    {
        $checker = app(AnswerChecker::class);
        app(TermInbox::class)->add($this->user, TermInbox::deck('creative'), null, 'deck');
        $this->assertSame(78, $this->user->terms()->count());

        $this->assertSame(44, $this->user->terms()->whereNotNull('picture')->whereNotNull('picture_note')->count());

        foreach ($this->user->terms as $term) {
            $this->assertTrue(Validator::make($term->only('picture'), ['picture' => ['nullable', new Drawing]])->passes(), $term->term);
            $this->assertCount(2, $term->situations, $term->term);
            $this->assertNotNull($term->effect, $term->term);
            foreach ([$term->term, ...$term->accept] as $form) {
                $this->assertSame('correct', $checker->check($term, $form), $form);
                foreach ([...$term->situations, $term->weak_prompt] as $cue) {
                    $this->assertDoesNotMatchRegularExpression('/(?<!\w)'.preg_quote($form, '/').'(?!\w)/i', $cue, $term->term);
                }
            }
            foreach ($term->also as $other) {
                $this->assertSame('alternative', $checker->check($term, $other), "$other for {$term->term}");
            }
        }
    }

    public function test_answers_are_read_kindly_but_not_loosely(): void
    {
        $checker = app(AnswerChecker::class);
        $texel = Term::make(['term' => 'Trim sheet', 'accept' => ['trim texture'], 'also' => ['Tileable']]);

        foreach (['trim sheet', 'Use a TRIM-SHEET!', 'trimsheets', 'trim sheat', 'a trim texture'] as $right) {
            $this->assertSame('correct', $checker->check($texel, $right), $right);
        }
        $this->assertSame('alternative', $checker->check($texel, 'make it tileable'));
        foreach (['sheet', 'texture', '!!', 'one texture made of strips that is shared, like a trim sheet'] as $wrong) {
            $this->assertSame('miss', $checker->check($texel, $wrong), $wrong);
        }
    }

    public function test_the_card_never_contains_the_word(): void
    {
        $snapshot = $this->study->snapshot($this->user);
        $this->assertStringNotContainsStringIgnoringCase($this->current()->term, json_encode($snapshot));
    }

    public function test_a_new_word_is_guessed_then_taught_then_recalled(): void
    {
        $term = $this->current();
        $taught = $this->study->answer($term, null);
        $this->assertSame(['miss', true, 0], [$taught['result'], $taught['first'], $taught['earned']]);
        $this->assertSame($term->prompt, $taught['term']['prompt']);

        $this->assertFalse($this->current()->is($term));
        $this->travel(10)->minutes();
        $this->assertTrue($this->current()->is($term));

        $this->assertSame(0, $this->study->answer($term->fresh(), $term->term)['earned']); // Minutes later isn't recall.
        $this->travel(1)->days();
        $this->assertSame(Points::RECALL, $this->study->answer($term->fresh(), $term->term)['earned']);
        $this->assertSame(Points::RECALL, $this->points());
    }

    public function test_a_word_already_known_skips_ahead(): void
    {
        $term = $this->current();
        $this->study->answer($term, $term->term);
        $this->assertSame(2, $term->fresh()->level);
    }

    public function test_another_word_that_fits_gets_a_second_try(): void
    {
        $term = $this->term('Tracer bullet');
        $this->climb($term, 2);

        $first = $this->study->answer($term->fresh(), 'vertical slice');
        $this->assertSame(['alternative', 'T', 2], [$first['result'], $first['hint'], $first['words']]);
        $this->assertArrayNotHasKey('term', $first);
        $this->assertSame(2, $term->fresh()->level);

        $earned = $this->points();
        $this->assertSame('hinted', $this->study->answer($term->fresh(), 'tracer bullet', hinted: true)['result']);
        $this->assertSame([2, $earned], [$term->fresh()->level, $this->points()]);
        $this->assertSame(['alternative', 'hinted'], $term->reviews()->latest('id')->limit(2)->pluck('result')->reverse()->values()->all());
    }

    public function test_a_miss_is_relearned_then_resumes_one_step_down(): void
    {
        $term = $this->term('Idempotent');
        $this->climb($term, 5);
        $this->assertGreaterThanOrEqual(14, $term->fresh()->held_days);

        $this->study->answer($term->fresh(), 'atomicity of it');
        $this->assertSame([0, 0], [$term->fresh()->level, $term->fresh()->held_days]);
        foreach ([1, 4, 5] as $level) {
            Carbon::setTestNow($term->fresh()->due_at);
            $this->study->answer($term->fresh(), 'idempotent');
            $this->assertSame($level, $term->fresh()->level);
        }
    }

    public function test_learned_means_recalled_after_fourteen_days_from_a_problem_not_seen_before(): void
    {
        $term = $this->term('Idempotent');
        $this->climb($term, 4);
        $snapshot = $this->study->snapshot($this->user);
        $this->assertSame(0, $snapshot['learned']);
        $this->assertSame(['kind' => 'held', 'text' => $term->situations[1]], $snapshot['card']['cue']);
        $this->assertNotContains('held', $term->reviews()->pluck('cue'));
        $this->assertGreaterThan(1, $term->reviews()->distinct()->count('cue'));

        $this->study->answer($term->fresh(), 'idempotent');
        $this->assertSame(1, $this->study->snapshot($this->user)['learned']);
        $this->assertSame(['right' => 1, 'total' => 1], app(Progress::class)->for($this->user)['unseen']);
    }

    public function test_a_repeated_answer_counts_once(): void
    {
        $term = $this->term('Idempotent');
        $this->climb($term, 1);
        $stale = $term->fresh(); // The same card, open on another screen.

        $this->study->answer($term->fresh(), 'idempotent');
        [$points, $reviews, $level] = [$this->points(), $term->reviews()->count(), $term->fresh()->level];
        $again = $this->study->answer($stale, 'idempotent');
        $this->assertSame(['correct', 0], [$again['result'], $again['earned']]);
        $this->assertSame([$points, $reviews, $level], [$this->points(), $term->reviews()->count(), $term->fresh()->level]);
    }

    public function test_mixing_up_two_words_shows_the_difference(): void
    {
        $this->climb($this->term('Atomic'), 1);
        $wrong = $this->study->answer($this->term('Schema'), 'atomic');
        $this->assertSame('Atomic', $wrong['mixed_up']['term']);
    }

    public function test_new_words_stop_at_the_daily_limit_and_resume_at_local_midnight(): void
    {
        foreach (range(1, config('vocab.new_per_day')) as $ignored) {
            $this->study->answer($this->current(), $this->current()->term);
        }
        $this->assertNull($this->current());
        $this->assertNotNull($this->current(extra: true));

        Carbon::setTestNow('2026-12-23 05:59:00'); // 11:59 pm in Chicago.
        $this->assertNull($this->current());
        Carbon::setTestNow('2026-12-23 06:01:00');
        $this->assertNotNull($this->current());
    }

    public function test_new_words_wait_while_reviews_pile_up(): void
    {
        $this->user->terms()->limit(30)->update(['level' => 1, 'due_at' => now()->addHours(20), 'reviewed_at' => now()->subDay()]);
        $snapshot = $this->study->snapshot($this->user);
        $this->assertNull($snapshot['card']);
        $this->assertTrue($snapshot['paused']);
        $this->assertNotNull($this->current(extra: true));
    }

    public function test_writing_is_offered_three_times_a_day_and_earns_nothing(): void
    {
        foreach ([true, true, true, false] as $i => $offered) {
            $term = $this->current();
            $this->assertSame($offered, $this->study->answer($term, $term->term)['write']);
            $this->study->practice($term, "Mine $i");
            $this->study->practice($term, "Mine $i"); // Resent.
        }
        $this->assertSame([4, 0], [TermUse::count(), $this->points()]);
    }

    public function test_only_unprompted_detected_uses_earn_points(): void
    {
        $term = $this->term('Idempotent');
        $at = CarbonImmutable::now();

        $this->study->reportUse($term);
        $this->assertSame(0, $this->points());
        $this->assertTrue($this->study->detectUse($term, $at, false)->unprompted);
        $this->assertNull($this->study->detectUse($term, $at->addHour(), false)); // Same word, same day.
        $this->assertSame(Points::REAL_USE, $this->points());

        $this->assertFalse($this->study->detectUse($term, $at->addDay(), true)->unprompted); // Right after /sharpen.
        $this->travel(2)->days();
        $this->climb($term, 1);
        $this->assertFalse($this->study->detectUse($term, CarbonImmutable::now(), false)->unprompted); // Just reviewed.
        $this->assertSame(Points::REAL_USE, $this->points());
        $this->assertSame(3, $this->study->usedDays($this->user));
    }

    public function test_everyday_words_are_not_looked_for(): void
    {
        $this->assertSame([], $this->term('Schema')->phrases());
        $this->assertSame(['Idempotent', 'idempotence', 'idempotency'], $this->term('Idempotent')->phrases());
        $this->assertNotContains('tracer', $this->term('Tracer bullet')->phrases());
        $this->assertContains('single source of truth', $this->term('Source of truth')->phrases());
    }

    public function test_the_steering_round_comes_once_a_day_when_caught_up(): void
    {
        $this->assertNull($this->study->snapshot($this->user)['round']); // A card is waiting.
        foreach (range(1, 5) as $ignored) {
            $this->study->answer($this->current(), $this->current()->term);
        }
        $round = $this->study->snapshot($this->user)['round'];
        Term::find($round['id'])->uses()->create(['kind' => TermUse::STEER, 'body' => 'Mine']);
        $this->assertNull($this->study->snapshot($this->user)['round']);
    }

    public function test_progress_counts_first_tries_by_gap(): void
    {
        $term = $this->term('Idempotent');
        $this->climb($term, 2); // Recalled after 1 day.
        $this->study->answer($term->fresh(), 'no idea'); // Missed after 3.
        $this->travel(10)->minutes();
        $this->study->answer($term->fresh(), 'idempotent'); // A retry, which doesn't count.

        $progress = app(Progress::class)->for($this->user);
        $this->assertSame([[1, 1], [0, 1], [0, 0], [0, 0]], $progress['recall']->map(fn ($r) => [$r['right'], $r['total']])->all());
        $this->assertSame(['Idempotent', 1], [$progress['hardest'][0]['term'], $progress['hardest'][0]['misses']]);
        $this->assertCount(8, $progress['weeks']);
    }

    public function test_sent_words_come_before_the_starter_deck_once_approved(): void
    {
        $item = ['term' => 'Ducking', 'definition' => 'Lowering music under speech.', 'prompt' => 'p'];
        app(TermInbox::class)->add($this->user, [$item], 'Audio', 'grok');
        $this->assertNotSame('Ducking', $this->current()->term);

        $this->user->terms()->where('key', 'ducking')->update(['status' => Term::ACTIVE]);
        $card = $this->study->snapshot($this->user)['card'];
        $this->assertSame(['kind' => 'meaning', 'text' => 'Lowering music under speech.'], $card['cue']); // It has nothing better.
    }

    public function test_the_picture_comes_with_the_answer_and_not_with_the_question(): void
    {
        $this->user->terms()->where('key', '!=', 'hitstop')->update(['status' => Term::SKIPPED]);
        $key = $this->user->createToken('Menu bar app', ['menubar'])->plainTextToken;

        $study = $this->withToken($key)->getJson('/api/study')->assertOk();
        $this->assertArrayNotHasKey('picture', $study->json('card'));
        $this->withToken($key)->postJson('/api/terms/'.$study->json('card.id').'/answer', ['answer' => 'hitstop'])
            ->assertOk()->assertJsonPath('term.picture', fn ($svg) => str_starts_with($svg, '<svg '));
    }
}
