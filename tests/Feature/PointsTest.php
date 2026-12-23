<?php

namespace Tests\Feature;

use App\Models\Term;
use App\Models\TermUse;
use App\Models\User;
use App\Services\Points;
use App\Services\Study;
use App\Services\TermInbox;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Laravel\Sanctum\Sanctum;
use Tests\TestCase;

class PointsTest extends TestCase
{
    use RefreshDatabase;

    private const TRIAL = ['model' => 'haiku', 'tries' => 3, 'weak_hits' => 0, 'strong_hits' => 3, 'weak_reply' => 'a', 'strong_reply' => 'b'];

    private User $user;

    private Term $term;

    protected function setUp(): void
    {
        parent::setUp();
        $this->travelTo('2026-12-22 18:00:00');
        $this->user = User::factory()->create();
        app(TermInbox::class)->addStarterDeck($this->user);
        $this->term = $this->user->terms()->first();
        Sanctum::actingAs($this->user, ['menubar']);
    }

    private function total(): int
    {
        return app(Points::class)->status($this->user)['total'];
    }

    public function test_points_come_from_studying_and_mostly_from_real_use(): void
    {
        $study = app(Study::class);
        $study->review($this->term, true, 'Mine');
        $this->assertSame(25, $this->total());
        $study->review($this->term, true, 'Mine'); // A repeat earns nothing.
        $this->assertSame(25, $this->total());

        $study->logUse($this->term, TermUse::REAL);
        $study->logUse($this->term, TermUse::REAL); // Same word, same day.
        $this->assertSame(75, $this->total());
        $this->travel(1)->days();
        $study->logUse($this->term, TermUse::REAL);
        $this->assertSame(125, $this->total());
    }

    public function test_each_level_takes_longer(): void
    {
        foreach ([[0, 1, 0, 100], [99, 1, 99, 100], [100, 2, 0, 200], [300, 3, 0, 300], [599, 3, 299, 300]] as [$total, $level, $into, $needed]) {
            $this->user->forceFill(['points' => $total])->save();
            $this->assertSame(compact('total', 'level', 'into', 'needed'), app(Points::class)->status($this->user));
        }
    }

    public function test_a_test_on_claude_is_kept_and_pays_once(): void
    {
        $url = "/api/terms/{$this->term->id}/trial";
        $this->postJson($url, self::TRIAL)->assertOk()->assertJsonPath('card.trial.strong_hits', 3)->assertJsonPath('points.total', 20);
        $this->postJson($url, ['strong_hits' => 1] + self::TRIAL)->assertJsonPath('card.trial.strong_hits', 1)->assertJsonPath('points.total', 20);
        $this->postJson($url, ['strong_hits' => 4] + self::TRIAL)->assertUnprocessable();

        Sanctum::actingAs(User::factory()->create(), ['menubar']);
        $this->postJson($url, self::TRIAL)->assertForbidden();
    }

    public function test_the_creative_deck_waits_in_the_inbox(): void
    {
        $this->artisan('vocab:add', ['deck' => 'creative'])->expectsOutput('36 added to the inbox, 0 already in the collection.')->assertSuccessful();
        $this->artisan('vocab:add', ['deck' => 'creative'])->expectsOutput('0 added to the inbox, 36 already in the collection.');

        $new = $this->user->terms()->where('status', Term::INBOX)->get();
        $this->assertSame(['3D modeling', '3D texturing', 'Game UI', 'Website UI'], $new->pluck('topic')->unique()->sort()->values()->all());
        $this->assertSame(0, $this->user->terms()->whereNull('effect')->count());
        foreach ($this->user->terms as $term) {
            $this->assertNotSame($term->weak_prompt, $term->prompt);
        }
    }
}
