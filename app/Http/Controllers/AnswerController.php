<?php

namespace App\Http\Controllers;

use App\Models\Term;
use App\Services\Study;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;

/** Answering cards, for both the web app and the menu bar app. */
class AnswerController extends Controller
{
    public function __construct(private Study $study) {}

    public function answer(Request $request, Term $term): array
    {
        Gate::authorize('own', $term);
        $data = $request->validate([
            'answer' => ['nullable', 'string', 'max:500'],
            'hinted' => ['boolean'],
        ]);

        return $this->study->answer($term, $data['answer'] ?? null, $data['hinted'] ?? false);
    }

    public function practice(Request $request, Term $term): array
    {
        Gate::authorize('own', $term);
        $this->study->practice($term, $request->validate(['body' => ['required', 'string', 'max:5000']])['body']);

        return ['saved' => true];
    }
}
