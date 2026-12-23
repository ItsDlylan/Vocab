<?php

namespace App\Http\Controllers\Api;

use App\Http\Controllers\Controller;
use App\Models\Term;
use App\Models\TermUse;
use App\Services\GrokBot;
use App\Services\Study;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;

/** What the menu bar app talks to. */
class StudyController extends Controller
{
    public function __construct(private Study $study) {}

    public function show(Request $request): array
    {
        return $this->study->snapshot($request->user(), $request->boolean('extra'));
    }

    public function review(Request $request, Term $term): array
    {
        Gate::authorize('own', $term);
        $data = $request->validate(['knew' => ['required', 'boolean']]);
        $this->study->review($term, $data['knew']);

        return $this->study->snapshot($request->user());
    }

    public function ask(Request $request, GrokBot $grok): array
    {
        $data = $request->validate(GrokBot::RULES);
        $grok->ask($request->user(), $data['topic'] ?? null, $data['count']);

        return $this->study->snapshot($request->user());
    }

    public function markUsed(Request $request, Term $term): array
    {
        Gate::authorize('own', $term);
        $data = $request->validate(['body' => ['nullable', 'string', 'max:5000']]);
        $this->study->logUse($term, TermUse::REAL, $data['body'] ?? null);

        return $this->study->snapshot($request->user(), $request->boolean('extra'));
    }
}
