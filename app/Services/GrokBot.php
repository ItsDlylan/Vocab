<?php

namespace App\Services;

use App\Models\User;
use App\Models\WordRequest;
use Illuminate\Http\Client\ConnectionException;
use Illuminate\Support\Facades\Http;
use Illuminate\Validation\ValidationException;

/**
 * Asks the owner's Grok bot for words by starting a routine through its webhook.
 * The bot answers later by calling add-terms on our MCP server.
 */
class GrokBot
{
    /** Validation for a request, shared by the web app and the menu bar app. */
    public const RULES = [
        'topic' => ['nullable', 'string', 'max:120'],
        'count' => ['required', 'integer', 'between:1,20'],
    ];

    /** @throws ValidationException when the bot can't be asked */
    public function ask(User $user, ?string $topic, int $count): WordRequest
    {
        if (! $this->connected($user)) {
            $this->fail('Connect the Grok webhook in Settings first.');
        }
        if ($user->wordRequests()->waiting()->exists()) {
            $this->fail('Grok is still working on your last request.');
        }

        $request = $user->wordRequests()->create(['topic' => $topic, 'count' => $count]);

        try {
            $response = Http::withToken($user->grok_webhook_key)
                ->withoutRedirecting()
                ->timeout(15)
                ->post($user->grok_webhook_url, [
                    'event' => 'words_requested',
                    'request_id' => $request->id,
                    'topic' => $topic,
                    'count' => $count,
                    'task' => $this->task($request),
                ]);
            $problem = $response->successful() ? null : match ($response->status()) {
                401, 403 => "Grok didn't accept the webhook key. Copy it again from the routine.",
                404 => "Grok doesn't recognize the webhook address. Copy it again from the routine.",
                429 => 'Grok is over its hourly limit. Try again later.',
                default => "Grok didn't start (error {$response->status()}). Check that the routine isn't paused.",
            };
        } catch (ConnectionException) {
            $problem = "Couldn't reach Grok. Try again in a minute.";
        }

        if ($problem) {
            $request->delete();
            $this->fail($problem);
        }

        return $request;
    }

    /** Close the request that a list answers. A list without an id is the bot's own, such as the daily one. */
    public function answered(User $user, ?int $requestId, int $added): void
    {
        $request = $requestId ? $user->wordRequests()->find($requestId) : null;

        $request?->update(['answered_at' => now(), 'added' => ($request->added ?? 0) + $added]);
    }

    /** @return array<string, mixed> What the UI needs to offer a request and follow it. */
    public function status(User $user): array
    {
        $last = $user->wordRequests()->latest('id')->first();

        return [
            'connected' => $this->connected($user),
            'last' => $last ? [...$last->only(['id', 'topic', 'count', 'added']), 'state' => $last->state()] : null,
        ];
    }

    private function connected(User $user): bool
    {
        return filled($user->grok_webhook_url) && filled($user->grok_webhook_key);
    }

    private function task(WordRequest $request): string
    {
        $about = $request->topic
            ? "about the topic in the \"topic\" field ({$request->topic})"
            : 'on a topic you choose from their progress';

        return "Vocab's owner wants {$request->count} new terms {$about}. In the Vocab connector, call get-progress first and avoid every term it lists. ".
            "Then call add-terms once with request_id {$request->id}, under the matching name from its topics list if there is one. Give every term a definition, an effect, two situations, an example prompt and a weak_prompt, a picture if the term is something you can see, and a source where you have one.";
    }

    private function fail(string $message): never
    {
        throw ValidationException::withMessages(['grok' => $message]);
    }
}
