<?php

namespace App\Http\Controllers;

use App\Models\Term;
use App\Services\GrokBot;
use App\Services\ListParser;
use App\Services\TermInbox;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Validator;
use Illuminate\Validation\Rule;
use Illuminate\Validation\ValidationException;
use Inertia\Inertia;
use Inertia\Response;

class LibraryController extends Controller
{
    public function index(Request $request, GrokBot $grok): Response
    {
        return Inertia::render('library', [
            'terms' => $request->user()->terms()
                ->where('status', '!=', Term::INBOX)
                ->with(['uses' => fn ($q) => $q->latest()->latest('id'), 'suggestions' => fn ($q) => $q->latest('id'), 'trials'])
                ->orderBy('key')
                ->get()
                ->map(fn (Term $t) => [...$t->makeHidden('trials')->toArray(), 'trial' => $t->trialSummary()]),
            'topic' => $request->string('topic')->toString() ?: null,
            'grok' => $grok->status($request->user()),
            'learnedDays' => config('vocab.learned_days'),
        ]);
    }

    public function inbox(Request $request, GrokBot $grok): Response
    {
        return Inertia::render('inbox', [
            'terms' => $request->user()->terms()->where('status', Term::INBOX)->orderBy('id')->get(),
            'grok' => $grok->status($request->user()),
            'topics' => $request->user()->terms()->whereNotNull('topic')->distinct()->orderBy('topic')->pluck('topic'),
        ]);
    }

    /** Approve or skip terms, or bring a skipped one back. */
    public function setStatus(Request $request): RedirectResponse
    {
        $data = $request->validate([
            'ids' => ['required', 'array'],
            'ids.*' => ['integer'],
            'status' => ['required', Rule::in([Term::ACTIVE, Term::SKIPPED])],
        ]);
        $request->user()->terms()->whereKey($data['ids'])->update(['status' => $data['status']]);

        return back();
    }

    /** Rename a topic. Using the name of another one merges the two. */
    public function renameTopic(Request $request): RedirectResponse
    {
        $data = $request->validate([
            'from' => ['nullable', 'string', 'max:120'],
            'to' => ['required', 'string', 'max:120'],
        ]);
        $request->user()->terms()->where('topic', $data['from'] ?? null)->update(['topic' => $data['to']]);

        return to_route('library', ['topic' => $data['to']]);
    }

    public function import(Request $request, ListParser $parser, TermInbox $inbox): RedirectResponse
    {
        $data = $request->validate(['list' => ['required', 'string', 'max:100000']]);
        $parsed = $parser->parse($data['list']);

        if ($parsed['terms'] === []) {
            throw ValidationException::withMessages([
                'list' => 'No terms found. Each one should look like "- **Term**: definition", with a Prompt line under it.',
            ]);
        }

        // Point at the term by name; "terms.3.prompt" means nothing to a person.
        $names = collect($parsed['terms'])->pluck('term');
        $validator = Validator::make($parsed, TermInbox::rules());
        if ($validator->fails()) {
            [, $index, $field] = explode('.', $validator->errors()->keys()[0]);
            throw ValidationException::withMessages([
                'list' => "\"{$names[$index]}\" has a missing or invalid ".str_replace('_', ' ', $field).'. Nothing was added.',
            ]);
        }

        $result = $inbox->add($request->user(), $parsed['terms'], $parsed['topic'], 'import');
        $message = count($result['added']).' added';
        if ($result['duplicates'] !== []) {
            $message .= ', '.count($result['duplicates']).' already in your collection';
        }

        return back()->with('status', $message.'.');
    }

    /** Ask the Grok bot for more words. */
    public function ask(Request $request, GrokBot $grok): RedirectResponse
    {
        $data = $request->validate(GrokBot::RULES);
        $grok->ask($request->user(), $data['topic'] ?? null, $data['count']);

        return back();
    }

    public function destroy(Term $term): RedirectResponse
    {
        Gate::authorize('own', $term);
        $term->delete();

        return back();
    }
}
