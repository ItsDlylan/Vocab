<?php

namespace App\Http\Controllers\Api;

use App\Http\Controllers\Controller;
use App\Models\Suggestion;
use App\Models\Term;
use App\Services\Study;
use App\Services\Suggestions;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\Rule;

/** The menu bar app runs Claude on the Mac and keeps what it finds here. */
class SuggestionController extends Controller
{
    public function candidates(Request $request, Suggestions $suggestions): array
    {
        return ['candidates' => $suggestions->candidates($request->user())];
    }

    public function store(Request $request, Term $term, Study $study): array
    {
        Gate::authorize('own', $term);
        $term->suggestions()->create($request->validate([
            'origin' => ['required', Rule::in([Suggestion::DAILY, Suggestion::ASKED])],
            'project' => ['required', 'string', 'max:255'],
            'place' => ['required', 'string', 'max:5000'],
            'why' => ['required', 'string', 'max:5000'],
            'prompt' => ['required', 'string', 'max:5000'],
        ]));

        return $study->snapshot($request->user());
    }
}
