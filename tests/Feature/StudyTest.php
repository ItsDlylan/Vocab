<?php

namespace Tests\Feature;

use App\Models\Term;
use App\Models\TermUse;
use App\Models\User;
use App\Services\Study;
use App\Services\TermInbox;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Carbon;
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

    public function test_the_starter_deck_is_well_formed(): void
    {
        $items = json_decode(file_get_contents(database_path('data/starter.json')), true);
        $this->assertCount($this->user->terms()->count(), $items); // No duplicates.
        $this->assertSame(0, $this->user->terms()->whereNull('weak_prompt')->count());
    }

    public function test_a_missed_word_returns_in_ten_minutes_ahead_of_new_ones(): void
    {
        $first = $this->current();
        $this->study->review($first, false);
        $this->assertNotTrue($this->current()->is($first));

        $this->travel(10)->minutes();
        $this->assertTrue($this->current()->is($first));
    }

    public function test_a_known_word_climbs_and_a_miss_resets_it(): void
    {
        $term = $this->current();
        foreach ([1, 2, 3, 4, 5, 5] as $level) {
            $this->study->review($term, true);
            $this->assertSame($level, $term->level);
            $this->travel(30)->days();
        }
        $this->assertSame(1, $this->study->snapshot($this->user)['learned']);
        $this->study->review($term, false);
        $this->assertSame(0, $term->level);
    }

    public function test_a_repeated_answer_counts_once(): void
    {
        $term = $this->current();
        $stale = $term->fresh(); // The same card, open on another screen.

        $this->study->review($term, true, 'Mine');
        $this->study->review($stale, true, 'Mine');
        $this->assertSame(1, $term->fresh()->level);
        $this->assertSame(1, $term->uses()->count());

        $this->study->review($stale, false, 'Another'); // Too late to count, but the writing is kept.
        $this->assertSame(1, $term->fresh()->level);
        $this->assertSame(2, $term->uses()->count());

        $this->travel(1)->days();
        $this->study->review($term, true, 'Mine');
        $this->assertSame(2, $term->fresh()->level);
        $this->assertSame(3, $term->uses()->count());
    }

    public function test_new_words_stop_at_the_daily_limit_and_resume_at_local_midnight(): void
    {
        foreach (range(1, config('vocab.new_per_day')) as $ignored) {
            $this->study->review($this->current(), true);
        }
        $this->assertNull($this->current());
        $this->assertNotNull($this->current(extra: true));

        Carbon::setTestNow('2026-12-23 05:59:00'); // 11:59 pm in Chicago.
        $this->assertNull($this->current());
        Carbon::setTestNow('2026-12-23 06:01:00');
        $this->assertNotNull($this->current());
    }

    public function test_sent_words_come_before_the_starter_deck_once_approved(): void
    {
        $item = ['term' => 'Ducking', 'definition' => 'd', 'prompt' => 'p'];
        app(TermInbox::class)->add($this->user, [$item], 'Audio', 'grok');
        $this->assertNotSame('Ducking', $this->current()->term);

        $this->user->terms()->where('key', 'ducking')->update(['status' => Term::ACTIVE]);
        $this->assertSame('Ducking', $this->current()->term);
    }

    public function test_every_other_review_asks_for_the_name(): void
    {
        $term = $this->current();
        $this->assertSame('new', $this->study->snapshot($this->user)['card']['mode']);
        $this->study->review($term, true);
        $this->travel(1)->days();

        $card = $this->study->snapshot($this->user)['card'];
        $this->assertSame($term->id, $card['id']);
        $this->assertSame('name', $card['mode']);
        $this->assertCount(4, array_unique($card['choices']));
        $this->assertContains($term->term, $card['choices']);
    }

    public function test_the_streak_counts_local_days_of_real_use_only(): void
    {
        $term = $this->current();
        $this->study->logUse($term, TermUse::PRACTICE, 'try');
        $this->assertSame(0, $this->study->streak($this->user));

        $this->study->logUse($term, TermUse::REAL);
        $this->assertSame(1, $this->study->streak($this->user));

        Carbon::setTestNow('2026-12-24 05:30:00'); // Still the 23rd in Chicago.
        $this->assertSame(1, $this->study->streak($this->user)); // Not broken yet.
        $this->study->logUse($term, TermUse::REAL);
        $this->assertSame(2, $this->study->streak($this->user));

        Carbon::setTestNow('2026-12-26 18:00:00'); // Missed the 24th and 25th.
        $this->assertSame(0, $this->study->streak($this->user));
    }
}
