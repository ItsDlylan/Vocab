<?php

namespace App\Http\Controllers\Api;

use App\Http\Controllers\Controller;
use App\Models\Term;
use App\Models\TermUse;
use App\Services\GrokBot;
use App\Services\Study;
use Carbon\CarbonImmutable;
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
        $this->study->reportUse($term, $data['body'] ?? null);

        return $this->study->snapshot($request->user(), $request->boolean('extra'));
    }

    /** The words to look for in real prompts, for the hook and /sharpen on the Mac. */
    public function words(Request $request): array
    {
        return ['words' => $request->user()->terms()->active()->orderBy('key')->get()
            ->map(fn (Term $t) => [...$t->only(['id', 'term', 'definition']), 'phrases' => $t->phrases()])];
    }

    /** Uses the hook found. The prompts themselves never leave the Mac. */
    public function detected(Request $request): array
    {
        $data = $request->validate([
            'uses' => ['present', 'array', 'max:500'],
            'uses.*.term_id' => ['required', 'integer'],
            'uses.*.at' => ['required', 'integer', 'min:0', 'max:'.(now()->timestamp + 300)],
            'uses.*.prompted' => ['required', 'boolean'],
        ]);
        $terms = $request->user()->terms()->findMany(array_column($data['uses'], 'term_id'))->keyBy('id');
        $recorded = collect($data['uses'])->sortBy('at')
            ->filter(fn ($use) => $terms->has($use['term_id'])
                && $this->study->detectUse($terms[$use['term_id']], CarbonImmutable::createFromTimestamp($use['at']), $use['prompted']));

        return ['recorded' => $recorded->count()];
    }

    /** The result of a round: the owner's own prompt against the vague one. */
    public function steered(Request $request, Term $term): array
    {
        Gate::authorize('own', $term);
        $data = $request->validate([
            'body' => ['required', 'string', 'max:5000'],
            'tries' => ['required', 'integer', 'between:1,10'],
            'hits' => ['required', 'integer', 'min:0', 'lte:tries'],
            'vague_hits' => ['required', 'integer', 'min:0', 'lte:tries'],
        ]);
        $term->uses()->create(['kind' => TermUse::STEER, 'body' => $data['body'], 'outcome' => collect($data)->except('body')]);

        return $this->study->snapshot($request->user());
    }
}
