import { AskGrok } from '@/components/ask-grok';
import { CopyButton } from '@/components/copy-button';
import { Meter } from '@/components/points-bar';
import { Steering } from '@/components/steering';
import { TermPrompt } from '@/components/term-prompt';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import AppLayout from '@/layouts/app-layout';
import { type GrokStatus, type Suggestion, type Trial } from '@/lib/study';
import { Head, Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';

interface Term {
    id: number;
    term: string;
    topic: string | null;
    category: string | null;
    definition: string;
    effect: string | null;
    trial: Trial | null;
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

const NO_TOPIC = 'No topic';
const topicOf = (t: Term) => t.topic ?? NO_TOPIC;
const topicUrl = (name: string) => `/library?topic=${encodeURIComponent(name)}`;
const words = (n: number) => `${n} ${n === 1 ? 'word' : 'words'}`;

/** Group by a label, in alphabetical order. */
function groupBy(terms: Term[], label: (t: Term) => string): [string, Term[]][] {
    const groups = new Map<string, Term[]>();
    for (const term of terms) groups.set(label(term), [...(groups.get(label(term)) ?? []), term]);
    return [...groups].sort(([a], [b]) => a.localeCompare(b));
}

interface Props {
    terms: Term[];
    /** The topic being browsed, or null for all of them. */
    topic: string | null;
    grok: GrokStatus;
    learnedLevel: number;
}

export default function Library({ terms, topic, grok, learnedLevel }: Props) {
    const [search, setSearch] = useState('');
    const [stage, setStage] = useState<Stage | ''>('');

    const stageOf = (t: Term): Stage =>
        t.status === 'skipped' ? 'Skipped' : t.level === null ? 'Not started' : t.level >= learnedLevel ? 'Learned' : 'Learning';

    const learnedIn = (group: Term[]) => group.filter((t) => stageOf(t) === 'Learned').length;

    const query = search.trim().toLowerCase();
    const has = (texts: (string | null)[]) => texts.some((text) => text?.toLowerCase().includes(query));
    const inTopic = topic === null ? terms : terms.filter((t) => topicOf(t) === topic);
    const shown = inTopic.filter(
        (t) =>
            (stage ? stageOf(t) === stage : t.status !== 'skipped') &&
            has([
                t.term,
                t.topic,
                t.category,
                t.definition,
                t.effect,
                t.prompt,
                t.weak_prompt,
                ...t.uses.map((u) => u.body),
                ...t.suggestions.flatMap((s) => [s.project, s.prompt]),
            ]),
    );
    const topics = groupBy(
        terms.filter((t) => t.status !== 'skipped'),
        topicOf,
    );
    const browsing = topic === null && !query && !stage;

    return (
        <AppLayout>
            <Head title={topic ?? 'Library'} />
            <main className="pt-6">
                {topic === null ? (
                    <h1 className="font-serif text-4xl font-semibold tracking-tight">Library</h1>
                ) : (
                    <TopicHeading name={topic} canRename={inTopic.length > 0} />
                )}
                <div className="mt-6 flex flex-wrap gap-2">
                    <Input
                        autoFocus
                        type="search"
                        aria-label={topic === null ? 'Search topics and words' : `Search ${topic}`}
                        placeholder={topic === null ? 'Search topics and words' : `Search ${topic}`}
                        className="bg-card w-full sm:w-96"
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                    />
                    <select aria-label="Progress" className={select} value={stage} onChange={(e) => setStage(e.target.value as Stage | '')}>
                        <option value="">Any progress</option>
                        {STAGES.map((s) => (
                            <option key={s}>{s}</option>
                        ))}
                    </select>
                </div>

                {browsing ? (
                    <ul className="mt-8 grid gap-3 sm:grid-cols-2">
                        {topics.map(([name, group]) => (
                            <li key={name}>
                                <Link href={topicUrl(name)} className="bg-card hover:border-foreground block h-full rounded-md border px-4 py-3">
                                    <span className="flex items-baseline justify-between gap-3">
                                        <span className="font-serif text-xl font-semibold">{name}</span>
                                        <span className="text-muted-foreground shrink-0 text-sm">
                                            {learnedIn(group)} of {group.length} learned
                                        </span>
                                    </span>
                                    <span className="text-muted-foreground mt-1 line-clamp-2 text-sm">{group.map((t) => t.term).join(', ')}</span>
                                    <Meter value={learnedIn(group)} max={group.length} label={`Learned in ${name}`} className="mt-3" />
                                </Link>
                            </li>
                        ))}
                    </ul>
                ) : (
                    <>
                        <p className="text-muted-foreground mt-6 text-sm" role="status">
                            {words(shown.length)}
                        </p>
                        {groupBy(shown, (t) => (topic === null ? topicOf(t) : (t.category ?? 'Other'))).map(([name, group]) => (
                            <section key={name} className="mt-6">
                                <h2 className="mb-2 text-lg font-medium">
                                    {topic === null ? (
                                        <Link href={topicUrl(name)} className="underline underline-offset-4">
                                            {name}
                                        </Link>
                                    ) : (
                                        name
                                    )}
                                </h2>
                                <ul>
                                    {group.map((term) => (
                                        <Row key={term.id} term={term} stage={stageOf(term)} />
                                    ))}
                                </ul>
                            </section>
                        ))}
                    </>
                )}

                {topic !== null && topic !== NO_TOPIC && !query && <AskGrok grok={grok} about={topic} />}
                {topic === null && query && !stage && shown.length === 0 && (
                    <>
                        <p className="mt-2">Nothing in your library matches "{search.trim()}".</p>
                        <AskGrok grok={grok} about={search.trim()} />
                    </>
                )}
            </main>
        </AppLayout>
    );
}

function TopicHeading({ name, canRename }: { name: string; canRename: boolean }) {
    const [editing, setEditing] = useState(false);
    const form = useForm({ from: name === NO_TOPIC ? null : name, to: name });

    return (
        <>
            <Link href="/library" className="text-muted-foreground hover:text-foreground text-sm underline underline-offset-4">
                All topics
            </Link>
            {editing ? (
                <form
                    className="mt-2 flex flex-wrap items-center gap-2"
                    onSubmit={(e) => {
                        e.preventDefault();
                        form.patch('/topics', { preserveState: 'errors' });
                    }}
                >
                    <Input
                        autoFocus
                        required
                        maxLength={120}
                        aria-label="Topic name"
                        onFocus={(e) => e.target.select()}
                        className="bg-card w-full sm:w-96"
                        value={form.data.to}
                        onChange={(e) => form.setData('to', e.target.value)}
                    />
                    <Button disabled={form.processing}>Save</Button>
                    <Button type="button" variant="ghost" onClick={() => setEditing(false)}>
                        Cancel
                    </Button>
                    <p className="text-muted-foreground w-full text-sm">Use the name of another topic to merge the two.</p>
                </form>
            ) : (
                <div className="mt-2 flex flex-wrap items-baseline gap-x-4">
                    <h1 className="font-serif text-4xl font-semibold tracking-tight">{name}</h1>
                    {canRename && (
                        <button className="cursor-pointer text-sm underline underline-offset-4" onClick={() => setEditing(true)}>
                            Rename
                        </button>
                    )}
                </div>
            )}
        </>
    );
}

function Row({ term, stage }: { term: Term; stage: Stage }) {
    return (
        <li className="border-t">
            <details>
                <summary className="grid cursor-pointer list-none items-baseline gap-x-6 gap-y-1 py-3 sm:grid-cols-[14rem_minmax(0,1fr)_6rem] [&::-webkit-details-marker]:hidden">
                    <span className="font-serif text-lg font-semibold">{term.term}</span>
                    <span className="text-muted-foreground">{term.definition}</span>
                    <span className="text-sm sm:text-right">{stage}</span>
                </summary>
                <Detail term={term} />
            </details>
        </li>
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
            <Steering effect={term.effect} trial={term.trial} />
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
