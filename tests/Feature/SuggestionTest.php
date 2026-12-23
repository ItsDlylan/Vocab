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
        Sanctum::actingAs($this->user, ['menubar']);
    }

    public function test_only_studied_words_are_candidates_and_a_found_one_rests(): void
    {
        $this->getJson('/api/candidates')->assertOk()->assertJsonCount(0, 'candidates');

        app(Study::class)->review($this->term, true);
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
        $this->postJson("$url/used", ['body' => self::FOUND['prompt']])->assertJsonPath('suggestion', null)->assertJsonPath('streak', 1);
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
}
