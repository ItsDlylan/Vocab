<?php

namespace App\Http\Controllers\Api;

use App\Http\Controllers\Controller;
use App\Models\Term;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;

/** Keeps every test of a word on Claude. */
class TrialController extends Controller
{
    public function __invoke(Request $request, Term $term): array
    {
        Gate::authorize('own', $term);
        $hits = ['required', 'integer', 'min:0', 'lte:tries'];
        $reply = ['required', 'string', 'max:10000'];
        $term->trials()->create($request->validate([
            'model' => ['required', 'string', 'max:60'],
            'tries' => ['required', 'integer', 'between:1,10'],
            'vague_hits' => $hits, 'word_hits' => $hits, 'plain_hits' => $hits,
            'vague_reply' => $reply, 'word_reply' => $reply, 'plain_reply' => $reply,
        ]));

        return ['trial' => $term->trialSummary()];
    }
}
