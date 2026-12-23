<?php

namespace Tests\Feature;

use App\Models\Term;
use App\Models\User;
use App\Services\Study;
use App\Services\TermInbox;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Inertia\Testing\AssertableInertia as Page;
use Laravel\Sanctum\Sanctum;
use Tests\TestCase;

class SuggestionTest extends TestCase
{
    use RefreshDatabase;

    private const FOUND = ['origin' => 'daily', 'project' => 'Shop', 'place' => 'a.php, pay()', 'why' => 'It charges twice.', 'prompt' => 'Make pay() idempotent.'];

    private User $user;

    private Term $term;

    protected function setUp(): void
    {
        parent::setUp();
        $this->user = User::factory()->create();
        app(TermInbox::class)->addStarterDeck($this->user);
        $this->term = $this->user->terms()->where('key', 'idempotent')->sole();
        $this->user->terms()->whereKeyNot($this->term->id)->update(['status' => Term::SKIPPED]);
        $this->term->update(['level' => 0, 'due_at' => now()->addMonth()]); // Caught up, so finds may show.
        Sanctum::actingAs($this->user, ['menubar']);
    }

    public function test_only_studied_words_are_candidates_and_a_found_one_rests(): void
    {
        $this->getJson('/api/candidates')->assertOk()->assertJsonCount(0, 'candidates');

        $this->term->update(['due_at' => now()]);
        app(Study::class)->answer($this->term, 'idempotent');
        $this->getJson('/api/candidates')->assertJsonCount(1, 'candidates')->assertJsonPath('candidates.0.term', 'Idempotent');

        $this->postJson("/api/terms/{$this->term->id}/suggestions", self::FOUND)->assertOk();
        $this->getJson('/api/candidates')->assertJsonCount(0, 'candidates');
        $this->travel(15)->days();
        $this->getJson('/api/candidates')->assertJsonCount(1, 'candidates');
    }

    public function test_a_daily_find_shows_until_its_prompt_is_used(): void
    {
        $url = "/api/terms/{$this->term->id}";
        $this->postJson("$url/suggestions", self::FOUND)->assertJsonPath('suggestion.term', 'Idempotent')->assertJsonPath('suggestion.project', 'Shop');

        $this->postJson("$url/used", ['body' => 'Another prompt'])->assertJsonPath('suggestion.place', 'a.php, pay()');
        $this->postJson("$url/used", ['body' => self::FOUND['prompt']])->assertJsonPath('suggestion', null)->assertJsonPath('used_days', 1);
        $this->assertNotNull($this->term->suggestions()->sole()->used_at);
    }

    public function test_a_daily_find_leaves_the_study_screen_after_a_day_but_stays_in_the_library(): void
    {
        $this->postJson("/api/terms/{$this->term->id}/suggestions", self::FOUND);
        $this->travel(25)->hours();
        $this->getJson('/api/study')->assertJsonPath('suggestion', null);

        $this->actingAs($this->user, 'web')->get('/library')
            ->assertInertia(fn (Page $page) => $page->where('terms', fn ($terms) => $terms->firstWhere('term', 'Idempotent')['suggestions'][0]['project'] === 'Shop'));
    }

    public function test_an_asked_for_find_is_kept_without_taking_over_the_study_screen(): void
    {
        $this->postJson("/api/terms/{$this->term->id}/suggestions", ['origin' => 'asked'] + self::FOUND)->assertOk()->assertJsonPath('suggestion', null);
        $this->assertSame(1, $this->term->suggestions()->count());
    }

    public function test_other_peoples_terms_and_grok_keys_are_refused(): void
    {
        Sanctum::actingAs(User::factory()->create(), ['menubar']);
        $this->postJson("/api/terms/{$this->term->id}/suggestions", self::FOUND)->assertForbidden();

        Sanctum::actingAs($this->user, ['grok']);
        $this->getJson('/api/candidates')->assertForbidden();
    }

    public function test_the_hook_reports_words_and_times_only(): void
    {
        $words = $this->getJson('/api/words')->assertOk()->json('words');
        $this->assertSame(['id', 'term', 'definition', 'phrases'], array_keys($words[0]));

        $use = ['term_id' => $this->term->id, 'at' => now()->timestamp, 'prompted' => false];
        $this->postJson('/api/uses', ['uses' => [$use, $use, ['term_id' => 999999] + $use]])->assertOk()->assertJsonPath('recorded', 1);
        $this->postJson('/api/uses', ['uses' => [$use]])->assertJsonPath('recorded', 0); // Resent after a lost reply.
        $this->assertNull($this->term->uses()->sole()->body);
    }

    public function test_tests_on_claude_add_up_and_a_round_is_kept(): void
    {
        $url = "/api/terms/{$this->term->id}";
        $trial = ['model' => 'haiku', 'tries' => 3, 'vague_hits' => 0, 'word_hits' => 3, 'plain_hits' => 2, 'vague_reply' => 'a', 'word_reply' => 'b', 'plain_reply' => 'c'];
        $this->postJson("$url/trial", $trial)->assertOk();
        $this->postJson("$url/trial", ['word_hits' => 1] + $trial)->assertJsonPath('trial.word_hits', 4)->assertJsonPath('trial.tries', 6);
        $this->postJson("$url/trial", ['word_hits' => 4] + $trial)->assertUnprocessable();
        $this->postJson("$url/steer", ['body' => 'Mine', 'tries' => 3, 'hits' => 2, 'vague_hits' => 0])->assertOk()->assertJsonPath('points', 0);
        $this->assertSame(2, $this->term->uses()->sole()->outcome['hits']);
    }
}
