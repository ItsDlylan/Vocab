<?php

namespace App\Http\Controllers\Settings;

use App\Http\Controllers\Controller;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Validation\Rule;
use Inertia\Inertia;
use Inertia\Response;

/** Keys for the Grok bot, Claude and the menu bar app. Each key can only do its own job. */
class ConnectionController extends Controller
{
    private const NAMES = ['grok' => 'Grok bot', 'claude' => 'Claude', 'menubar' => 'Menu bar app'];

    /** Claude uses the same three tools as Grok. */
    private const ABILITIES = ['grok' => 'grok', 'claude' => 'grok', 'menubar' => 'menubar'];

    public function index(Request $request): Response
    {
        return Inertia::render('settings/connections', [
            'keys' => $request->user()->tokens()->latest()->latest('id')->get()->map(fn ($token) => [
                'id' => $token->id,
                'name' => $token->name,
                'created_at' => $token->created_at,
                'last_used_at' => $token->last_used_at,
            ]),
            'newKey' => $request->session()->get('newKey'),
            'mcpUrl' => url('/mcp'),
            'appUrl' => url('/'),
            'webhookConnected' => filled($request->user()->grok_webhook_url),
        ]);
    }

    public function store(Request $request): RedirectResponse
    {
        $data = $request->validate(['kind' => ['required', Rule::in(array_keys(self::NAMES))]]);
        $token = $request->user()->createToken(self::NAMES[$data['kind']], [self::ABILITIES[$data['kind']]]);

        // Shown once; only a hash is stored.
        return to_route('connections')->with('newKey', ['kind' => $data['kind'], 'value' => $token->plainTextToken]);
    }

    /** Where to reach the Grok routine that writes new words. Never sent back to the browser. */
    public function saveWebhook(Request $request): RedirectResponse
    {
        // People may paste the ready-made header instead of the bare key.
        $request->merge(['key' => preg_replace('/^(Authorization:\s*)?Bearer\s+/i', '', trim((string) $request->input('key')))]);
        $data = $request->validate([
            'url' => ['required', 'url:https', 'max:2048'],
            'key' => ['required', 'string', 'max:1000'],
        ]);
        $request->user()->forceFill(['grok_webhook_url' => $data['url'], 'grok_webhook_key' => $data['key']])->save();

        return to_route('connections');
    }

    public function removeWebhook(Request $request): RedirectResponse
    {
        $request->user()->forceFill(['grok_webhook_url' => null, 'grok_webhook_key' => null])->save();

        return to_route('connections');
    }

    public function destroy(Request $request, int $key): RedirectResponse
    {
        $request->user()->tokens()->whereKey($key)->delete();

        return to_route('connections');
    }
}
