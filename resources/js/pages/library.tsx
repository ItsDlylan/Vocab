import { CopyButton } from '@/components/copy-button';
import { TermPrompt } from '@/components/term-prompt';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import AppLayout from '@/layouts/app-layout';
import { type Suggestion } from '@/lib/study';
import { Head, router } from '@inertiajs/react';
import { useMemo, useState } from 'react';

interface Term {
    id: number;
    term: string;
    topic: string | null;
    category: string | null;
    definition: string;
    weak_prompt: string | null;
    prompt: string;
    source_title: string | null;
    source_url: string | null;
    status: 'active' | 'skipped';
    level: number | null;
    uses: { id: number; kind: 'practice' | 'real'; body: string | null; created_at: string }[];
    suggestions: (Omit<Suggestion, 'term'> & { used_at: string | null })[];
}

type Stage = 'Learned' | 'Learning' | 'Not started' | 'Skipped';
const STAGES: Stage[] = ['Learned', 'Learning', 'Not started', 'Skipped'];
const select = 'border-input bg-card h-9 rounded-md border px-2 text-sm';

export default function Library({ terms, learnedLevel }: { terms: Term[]; learnedLevel: number }) {
    const [search, setSearch] = useState('');
    const [stage, setStage] = useState<Stage | ''>('');
    const [topic, setTopic] = useState('');

    const stageOf = (t: Term): Stage =>
        t.status === 'skipped' ? 'Skipped' : t.level === null ? 'Not started' : t.level >= learnedLevel ? 'Learned' : 'Learning';

    const topics = useMemo(() => [...new Set(terms.map((t) => t.topic).filter((t): t is string => !!t))].sort(), [terms]);
    const query = search.trim().toLowerCase();
    const shown = terms.filter(
        (t) =>
            (stage ? stageOf(t) === stage : t.status !== 'skipped') &&
            (!topic || t.topic === topic) &&
            [
                t.term,
                t.definition,
                t.prompt,
                t.weak_prompt,
                ...t.uses.map((u) => u.body),
                ...t.suggestions.flatMap((s) => [s.project, s.prompt]),
            ].some((text) => text?.toLowerCase().includes(query)),
    );

    return (
        <AppLayout>
            <Head title="Library" />
            <main className="pt-6">
                <h1 className="font-serif text-4xl font-semibold tracking-tight">Library</h1>
                <div className="mt-6 flex flex-wrap gap-2">
                    <Input
                        type="search"
                        aria-label="Search words and prompts"
                        placeholder="Search words and prompts"
                        className="bg-card w-full sm:w-72"
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                    />
                    <select aria-label="Progress" className={select} value={stage} onChange={(e) => setStage(e.target.value as Stage | '')}>
                        <option value="">Any progress</option>
                        {STAGES.map((s) => (
                            <option key={s}>{s}</option>
                        ))}
                    </select>
                    <select aria-label="Topic" className={`${select} max-w-60`} value={topic} onChange={(e) => setTopic(e.target.value)}>
                        <option value="">Any topic</option>
                        {topics.map((t) => (
                            <option key={t}>{t}</option>
                        ))}
                    </select>
                </div>

                <p className="text-muted-foreground mt-6 mb-2 text-sm" role="status">
                    {shown.length} {shown.length === 1 ? 'word' : 'words'}
                </p>
                <ul>
                    {shown.map((term) => (
                        <li key={term.id} className="border-t">
                            <details>
                                <summary className="grid cursor-pointer list-none items-baseline gap-x-6 gap-y-1 py-3 sm:grid-cols-[14rem_minmax(0,1fr)_6rem] [&::-webkit-details-marker]:hidden">
                                    <span className="font-serif text-lg font-semibold">{term.term}</span>
                                    <span className="text-muted-foreground">{term.definition}</span>
                                    <span className="text-sm sm:text-right">{stageOf(term)}</span>
                                </summary>
                                <Detail term={term} />
                            </details>
                        </li>
                    ))}
                </ul>
            </main>
        </AppLayout>
    );
}

function Detail({ term }: { term: Term }) {
    const written = term.uses.filter((u) => u.body);
    const real = term.uses.filter((u) => u.kind === 'real').length;
    const options = { preserveScroll: true, preserveState: true };

    return (
        <div className="max-w-2xl space-y-4 pb-6 sm:ml-[15.5rem]">
            {term.weak_prompt && <p className="text-muted-foreground">Instead of: {term.weak_prompt}</p>}
            <p>
                <TermPrompt prompt={term.prompt} term={term.term} />
            </p>
            {written.length > 0 && (
                <div>
                    <h2 className="text-sm font-medium">Prompts you wrote</h2>
                    <ul className="mt-1 space-y-2">
                        {written.map((use) => (
                            <li key={use.id} className="whitespace-pre-wrap">
                                <TermPrompt prompt={use.body!} term={term.term} />
                            </li>
                        ))}
                    </ul>
                </div>
            )}
            {term.suggestions.length > 0 && (
                <div>
                    <h2 className="text-sm font-medium">Places Claude found in your projects</h2>
                    <ul className="mt-1 space-y-4">
                        {term.suggestions.map((s) => (
                            <li key={s.id}>
                                <p className="text-muted-foreground text-sm break-words">
                                    {s.project}: {s.place}
                                </p>
                                <p className="mt-1">{s.why}</p>
                                <p className="mt-1 whitespace-pre-wrap">
                                    <TermPrompt prompt={s.prompt} term={term.term} />
                                </p>
                                <div className="mt-2 flex items-center gap-2">
                                    <CopyButton text={s.prompt} label="Copy prompt" />
                                    {s.used_at ? (
                                        <span className="text-muted-foreground text-sm">Used</span>
                                    ) : (
                                        term.status === 'active' && (
                                            <Button
                                                variant="secondary"
                                                size="sm"
                                                onClick={() => router.post(`/terms/${term.id}/used`, { body: s.prompt }, options)}
                                            >
                                                I used it
                                            </Button>
                                        )
                                    )}
                                </div>
                            </li>
                        ))}
                    </ul>
                </div>
            )}
            <p className="text-muted-foreground text-sm">
                {[term.topic, term.category].filter(Boolean).join(', ')}
                {real > 0 && `. Used for real ${real === 1 ? 'once' : `${real} times`}`}
                {term.source_url && (
                    <>
                        {'. '}
                        <a href={term.source_url} target="_blank" rel="noreferrer" className="underline underline-offset-4">
                            {term.source_title ?? 'Source'}
                        </a>
                    </>
                )}
            </p>
            <div className="flex flex-wrap gap-2">
                <CopyButton text={term.prompt} label="Copy prompt" />
                {term.status === 'active' ? (
                    <>
                        <Button variant="secondary" size="sm" onClick={() => router.post(`/terms/${term.id}/used`, {}, options)}>
                            Used it today
                        </Button>
                        <Button variant="ghost" size="sm" onClick={() => router.patch('/terms', { ids: [term.id], status: 'skipped' }, options)}>
                            Stop studying
                        </Button>
                    </>
                ) : (
                    <>
                        <Button variant="secondary" size="sm" onClick={() => router.patch('/terms', { ids: [term.id], status: 'active' }, options)}>
                            Study this
                        </Button>
                        <Button
                            variant="ghost"
                            size="sm"
                            onClick={() => confirm(`Delete "${term.term}" and its history?`) && router.delete(`/terms/${term.id}`, options)}
                        >
                            Delete
                        </Button>
                    </>
                )}
            </div>
        </div>
    );
}
