<?php

namespace App\Http\Controllers;

use App\Models\Term;
use App\Models\TermUse;
use App\Services\Study;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class TodayController extends Controller
{
    public function __construct(private Study $study) {}

    public function show(Request $request): Response
    {
        return Inertia::render('today', $this->study->snapshot($request->user(), $request->boolean('extra')));
    }

    public function review(Request $request, Term $term): RedirectResponse
    {
        Gate::authorize('own', $term);
        $data = $request->validate([
            'knew' => ['required', 'boolean'],
            'practice' => ['nullable', 'string', 'max:5000'],
        ]);
        $this->study->review($term, $data['knew'], $data['practice'] ?? null);

        return to_route('today');
    }

    public function markUsed(Request $request, Term $term): RedirectResponse
    {
        Gate::authorize('own', $term);
        $data = $request->validate(['body' => ['nullable', 'string', 'max:5000']]);
        $this->study->logUse($term, TermUse::REAL, $data['body'] ?? null);

        return back();
    }
}
