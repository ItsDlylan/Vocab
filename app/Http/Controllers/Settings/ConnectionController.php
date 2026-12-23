<?php

namespace App\Http\Controllers\Settings;

use App\Http\Controllers\Controller;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Validation\Rule;
use Inertia\Inertia;
use Inertia\Response;

/** Keys for the Grok bot and the menu bar app. Each key can only do its own job. */
class ConnectionController extends Controller
{
    private const NAMES = ['grok' => 'Grok bot', 'menubar' => 'Menu bar app'];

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
        ]);
    }

    public function store(Request $request): RedirectResponse
    {
        $data = $request->validate(['kind' => ['required', Rule::in(array_keys(self::NAMES))]]);
        $token = $request->user()->createToken(self::NAMES[$data['kind']], [$data['kind']]);

        // Shown once; only a hash is stored.
        return to_route('connections')->with('newKey', ['kind' => $data['kind'], 'value' => $token->plainTextToken]);
    }

    public function destroy(Request $request, int $key): RedirectResponse
    {
        $request->user()->tokens()->whereKey($key)->delete();

        return to_route('connections');
    }
}
