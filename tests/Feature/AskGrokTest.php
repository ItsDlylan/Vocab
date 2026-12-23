<?php

namespace Tests\Feature;

use App\Mcp\Servers\VocabServer;
use App\Mcp\Tools\AddTerms;
use App\Models\User;
use App\Services\GrokBot;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Http\Client\Request;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Http;
use Tests\TestCase;

class AskGrokTest extends TestCase
{
    use RefreshDatabase;

    private const URL = 'https://grok.example/hook';

    private const TERM = ['situations' => ['a', 'b'], 'term' => 'Easing', 'definition' => 'd', 'prompt' => 'p'];

    private User $user;

    protected function setUp(): void
    {
        parent::setUp();
        Http::preventStrayRequests();
        $this->actingAs($this->user = User::factory()->create());
    }

    private function connect(): void
    {
        $this->put('/settings/connections/webhook', ['url' => self::URL, 'key' => 'Authorization: Bearer s3cret'])->assertSessionHasNoErrors();
    }

    private function state(): ?string
    {
        return app(GrokBot::class)->status($this->user)['last']['state'] ?? null;
    }

    public function test_the_webhook_is_encrypted_and_never_shown(): void
    {
        $this->connect();

        $this->assertStringNotContainsString('s3cret', DB::table('users')->value('grok_webhook_key'));
        $this->get('/settings/connections')->assertOk()->assertDontSee('s3cret')->assertDontSee('grok.example');
        $this->put('/settings/connections/webhook', ['url' => 'http://grok.example', 'key' => 'k'])->assertSessionHasErrors('url');
        $this->delete('/settings/connections/webhook');
        $this->assertNull($this->user->fresh()->grok_webhook_key);
    }

    public function test_asking_starts_the_routine_and_the_answer_closes_the_request(): void
    {
        $this->connect();
        Http::fake([self::URL => Http::response()]);

        $this->post('/inbox/ask', ['topic' => 'Animation', 'count' => 10])->assertSessionHasNoErrors();
        $request = $this->user->wordRequests()->sole();
        Http::assertSent(fn (Request $sent) => $sent->hasHeader('Authorization', 'Bearer s3cret')
            && $sent['topic'] === 'Animation' && $sent['count'] === 10 && $sent['request_id'] === $request->id);
        $this->assertSame('waiting', $this->state());

        // One at a time.
        $this->post('/inbox/ask', ['count' => 5])->assertSessionHasErrors('grok');

        VocabServer::actingAs($this->user)->tool(AddTerms::class, ['topic' => 'Animation', 'terms' => [self::TERM], 'request_id' => $request->id])->assertOk();
        $this->assertSame('answered', $this->state());
        $this->assertSame(1, $request->fresh()->added);
    }

    public function test_a_daily_list_leaves_the_waiting_request_open(): void
    {
        $this->connect();
        Http::fake([self::URL => Http::response()]);
        $this->post('/inbox/ask', ['count' => 5]);

        VocabServer::actingAs($this->user)->tool(AddTerms::class, ['topic' => 'T', 'terms' => [self::TERM]])->assertOk();
        $this->assertSame(1, $this->user->terms()->count());
        $this->assertSame('waiting', $this->state());
    }

    public function test_a_silent_bot_can_be_asked_again(): void
    {
        $this->connect();
        Http::fake([self::URL => Http::response()]);
        $this->post('/inbox/ask', ['count' => 5]);
        $this->travel(16)->minutes();

        $this->assertSame('late', $this->state());
        $this->post('/inbox/ask', ['count' => 5])->assertSessionHasNoErrors();
    }

    public function test_a_refusal_is_explained_and_leaves_nothing_waiting(): void
    {
        $this->post('/inbox/ask', ['count' => 5])->assertSessionHasErrors(['grok' => 'Connect the Grok webhook in Settings first.']);
        $this->connect();

        Http::fake([self::URL => Http::sequence()->push(status: 401)->push(status: 429)->pushFailedConnection()]);
        foreach (['key', 'hourly limit', "Couldn't reach"] as $reason) {
            $this->post('/inbox/ask', ['count' => 5])->assertSessionHasErrors('grok');
            $this->assertStringContainsString($reason, session('errors')->first('grok'));
        }
        $this->assertNull($this->state());
    }

    public function test_the_menu_bar_app_can_ask_too(): void
    {
        $this->connect();
        Http::fake([self::URL => Http::response()]);
        $key = $this->user->createToken('m', ['menubar'])->plainTextToken;

        $this->withToken($key)->postJson('/api/ask', ['topic' => '', 'count' => 10])->assertOk()->assertJsonPath('grok.last.state', 'waiting');
        $this->postJson('/api/ask', ['count' => 10])->assertUnprocessable()->assertJsonPath('message', 'Grok is still working on your last request.');
    }
}
