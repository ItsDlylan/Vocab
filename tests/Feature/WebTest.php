<?php

namespace Tests\Feature;

use App\Models\Term;
use App\Models\User;
use App\Services\TermInbox;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Inertia\Testing\AssertableInertia as Page;
use Tests\TestCase;

class WebTest extends TestCase
{
    use RefreshDatabase;

    private function user(): User
    {
        $user = User::factory()->create();
        app(TermInbox::class)->addStarterDeck($user);

        return $user;
    }

    public function test_guests_are_sent_to_login(): void
    {
        foreach (['/today', '/library', '/inbox', '/settings/connections'] as $url) {
            $this->get($url)->assertRedirect('/login');
        }
    }

    public function test_a_card_is_answered_and_a_prompt_kept(): void
    {
        $user = $this->user();
        $term = $user->terms()->first();

        $this->actingAs($user)->postJson("/terms/{$term->id}/answer", ['answer' => $term->term])
            ->assertOk()->assertJsonPath('result', 'correct')->assertJsonPath('term.prompt', $term->prompt);
        $this->postJson("/terms/{$term->id}/practice", ['body' => 'My prompt'])->assertOk();

        $this->assertSame('My prompt', $term->uses()->sole()->body);
        $this->get('/library')->assertInertia(fn (Page $page) => $page->component('library')->has('terms', $user->terms()->count()));
        $this->get('/progress')->assertInertia(fn (Page $page) => $page->component('progress')->has('recall', 4));
    }

    public function test_the_library_opens_a_topic(): void
    {
        $this->actingAs($this->user())->get('/library?topic=Website%20UI')
            ->assertInertia(fn (Page $page) => $page->component('library')->where('topic', 'Website UI')->has('grok'));
        $this->get('/library')->assertInertia(fn (Page $page) => $page->where('topic', null));
    }

    public function test_renaming_a_topic_to_another_merges_them_for_one_person_only(): void
    {
        [$user, $other] = [$this->user(), $this->user()];
        $topics = fn (User $u) => $u->terms()->distinct()->orderBy('topic')->pluck('topic')->all();

        $this->actingAs($user)->patch('/topics', ['from' => 'Game design', 'to' => 'Coding'])->assertRedirect('/library?topic=Coding');

        $this->assertSame(['Coding', 'Directing agents', 'Website UI'], $topics($user));
        $this->assertSame(['Coding', 'Directing agents', 'Game design', 'Website UI'], $topics($other));
    }

    public function test_a_topic_in_other_capitals_joins_the_existing_one(): void
    {
        $user = $this->user();
        app(TermInbox::class)->add($user, [['term' => 'Skeleton screen', 'definition' => 'd', 'prompt' => 'p']], ' website  ui', 'grok');
        $this->assertSame('Website UI', $user->terms()->where('key', 'skeleton screen')->sole()->topic);
    }

    public function test_a_pasted_list_goes_through_the_inbox(): void
    {
        $user = $this->user();
        $list = file_get_contents(base_path('tests/Fixtures/grok-list.md'));

        $this->actingAs($user)->post('/inbox', ['list' => $list])->assertSessionHas('status', '3 added.');
        $this->post('/inbox', ['list' => $list])->assertSessionHas('status', '0 added, 3 already in your collection.');
        $this->get('/inbox')->assertInertia(fn (Page $page) => $page->has('terms', 3)->where('inboxCount', 3));

        $ids = $user->terms()->where('status', Term::INBOX)->pluck('id');
        $this->patch('/terms', ['ids' => [$ids[0], $ids[1]], 'status' => 'active']);
        $this->patch('/terms', ['ids' => [$ids[2]], 'status' => 'skipped']);
        $this->get('/today')->assertInertia(fn (Page $page) => $page->where('card.cue.kind', 'meaning')->where('inbox', 0));
    }

    public function test_a_bad_list_explains_itself_and_adds_nothing(): void
    {
        $user = $this->user();
        $this->actingAs($user)->post('/inbox', ['list' => 'hello'])->assertSessionHasErrors('list');
        $this->post('/inbox', ['list' => "- **Good**: Fine.\n  Prompt: ok\n- **Bad**: No prompt."])
            ->assertSessionHasErrors(['list' => '"Bad" has a missing or invalid prompt. Nothing was added.']);
        $this->assertSame(0, $user->terms()->where('status', Term::INBOX)->count());
    }

    public function test_other_peoples_terms_are_off_limits(): void
    {
        $term = $this->user()->terms()->first();
        $this->actingAs(User::factory()->create());

        $this->postJson("/terms/{$term->id}/answer")->assertForbidden();
        $this->post("/terms/{$term->id}/used")->assertForbidden();
        $this->delete("/terms/{$term->id}")->assertForbidden();
        $this->patch('/terms', ['ids' => [$term->id], 'status' => 'skipped']);
        $this->assertSame(Term::ACTIVE, $term->fresh()->status);
    }
}
