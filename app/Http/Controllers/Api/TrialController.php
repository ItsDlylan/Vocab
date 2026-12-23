<?php

namespace App\Http\Controllers\Api;

use App\Http\Controllers\Controller;
use App\Models\Term;
use App\Services\Points;
use App\Services\Study;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;

/** Keeps the result of testing a word on Claude: the vague prompt against the precise one. */
class TrialController extends Controller
{
    public function __invoke(Request $request, Term $term, Study $study, Points $points): array
    {
        Gate::authorize('own', $term);
        $trial = $request->validate([
            'model' => ['required', 'string', 'max:60'],
            'tries' => ['required', 'integer', 'between:1,10'],
            'weak_hits' => ['required', 'integer', 'min:0', 'lte:tries'],
            'strong_hits' => ['required', 'integer', 'min:0', 'lte:tries'],
            'weak_reply' => ['required', 'string', 'max:10000'],
            'strong_reply' => ['required', 'string', 'max:10000'],
        ]);

        if ($term->trial === null) {
            $points->award($term, Points::TRIAL);
        }
        $term->update(['trial' => $trial]);

        return $study->snapshot($request->user());
    }
}
