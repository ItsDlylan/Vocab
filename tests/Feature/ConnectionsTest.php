<?php

namespace Tests\Feature;

use App\Mcp\Servers\VocabServer;
use App\Mcp\Tools\AddTerms;
use App\Mcp\Tools\GetProgress;
use App\Mcp\Tools\LogUse;
use App\Models\Term;
use App\Models\TermUse;
use App\Models\User;
use App\Services\TermInbox;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

class ConnectionsTest extends TestCase
{
    use RefreshDatabase;

    private User $user;

    protected function setUp(): void
    {
        parent::setUp();
        $this->user = User::factory()->create();
        app(TermInbox::class)->addStarterDeck($this->user);
    }

    private function key(string $kind): string
    {
        $this->actingAs($this->user)->post('/settings/connections', ['kind' => $kind])->assertRedirect();
        $key = session('newKey')['value'];
        $this->app['auth']->forgetGuards();
        $this->flushSession();

        return $key;
    }

    private function mcp(string $key, string $method = 'tools/list')
    {
        return $this->withToken($key)->postJson('/mcp', ['jsonrpc' => '2.0', 'id' => 1, 'method' => $method, 'params' => (object) []]);
    }

    public function test_the_grok_key_opens_mcp_and_nothing_else(): void
    {
        $key = $this->key('grok');

        $this->mcp($key)->assertOk()->assertJsonCount(3, 'result.tools');
        $this->withToken($key)->getJson('/api/study')->assertForbidden();
    }

    public function test_the_menu_bar_key_opens_the_study_api_and_nothing_else(): void
    {
        $key = $this->key('menubar');
        $study = $this->withToken($key)->getJson('/api/study')->assertOk();
        $id = $study->json('card.id');

        $term = Term::find($id)->term;
        $this->withToken($key)->postJson("/api/terms/$id/answer", ['answer' => $term])->assertOk()->assertJsonPath('term.term', $term);
        $this->withToken($key)->postJson("/api/terms/$id/used", ['body' => 'My real prompt'])->assertOk()->assertJsonPath('used_days', 1)->assertJsonPath('points', 0);
        $this->assertSame('My real prompt', TermUse::sole()->body);
        $this->mcp($key)->assertForbidden();
    }

    public function test_a_removed_or_missing_key_is_refused(): void
    {
        $key = $this->key('menubar');
        $this->user->tokens()->delete();

        $this->withToken($key)->getJson('/api/study')->assertUnauthorized();
        $this->withoutToken()->postJson('/mcp', [])->assertUnauthorized();
    }

    public function test_grok_can_add_terms_to_the_inbox(): void
    {
        $situations = ['Music drowns out the voice.', 'You want the song quieter under speech.'];
        $ducking = ['situations' => $situations, 'term' => 'Ducking', 'definition' => 'Lowering music under speech.', 'prompt' => 'Duck the music.', 'source_url' => 'https://example.com'];
        $known = ['situations' => $situations, 'term' => ' IDEMPOTENT ', 'definition' => 'Changed', 'prompt' => 'Changed'];

        VocabServer::actingAs($this->user)->tool(AddTerms::class, ['topic' => 'Audio', 'terms' => [$ducking, $known]])
            ->assertOk()->assertSee(['"added":["Ducking"]', '"duplicates":["IDEMPOTENT"]']);

        $term = $this->user->terms()->where('key', 'ducking')->sole();
        $this->assertSame([Term::INBOX, 'grok', 'Audio'], [$term->status, $term->origin, $term->topic]);
        $this->assertNotSame('Changed', $this->user->terms()->where('key', 'idempotent')->sole()->definition);
    }

    public function test_grok_cannot_send_unsafe_links(): void
    {
        $bad = ['situations' => ['a', 'b'], 'term' => 'X', 'definition' => 'd', 'prompt' => 'p', 'source_url' => 'javascript:alert(1)'];

        VocabServer::actingAs($this->user)->tool(AddTerms::class, ['topic' => 'T', 'terms' => [$bad]])->assertHasErrors();
        $this->assertFalse($this->user->terms()->where('key', 'x')->exists());
    }

    public function test_grok_can_read_progress_and_log_a_use(): void
    {
        VocabServer::actingAs($this->user)->tool(LogUse::class, ['term' => 'idempotent'])->assertOk()->assertSee('"days_used_in_last_30":1');
        VocabServer::actingAs($this->user)->tool(LogUse::class, ['term' => 'nonsense'])->assertHasErrors();
        VocabServer::actingAs($this->user)->tool(GetProgress::class)->assertOk()->assertSee(['"days_used_in_last_30":1', 'Tracer bullet', '"topics":["Coding","Directing agents"']);
    }
}
