import { AskGrok } from '@/components/ask-grok';
import { CopyButton } from '@/components/copy-button';
import { Picture } from '@/components/picture';
import { Meter } from '@/components/points-bar';
import { Steering } from '@/components/steering';
import { TermPrompt } from '@/components/term-prompt';
import { TopicFields } from '@/components/topic-fields';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import AppLayout from '@/layouts/app-layout';
import { type GrokStatus, type Suggestion, type Word, drawingUrl } from '@/lib/study';
import { type SharedData } from '@/types';
import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

interface Term extends Omit<Word, 'situation'> {
    status: 'active' | 'skipped';
    level: number | null;
    uses: { id: number; kind: 'practice' | 'steer' | 'real'; body: string | null; created_at: string }[];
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

/** A topic that was made or described. Others only exist as a label on words. */
interface Topic {
    id: number;
    name: string;
    goal: string | null;
    covers: string | null;
}

interface Props {
    terms: Term[];
    topics: Topic[];
    /** How many words in each topic are in the inbox. */
    waiting: Record<string, number>;
    /** The topic being browsed, or null for all of them. */
    topic: string | null;
    grok: GrokStatus;
    learnedDays: number;
}

export default function Library({ terms, topics: made, waiting, topic, grok, learnedDays }: Props) {
    const { status } = usePage<SharedData>().props;
    const [search, setSearch] = useState('');
    const [stage, setStage] = useState<Stage | ''>('');

    const stageOf = (t: Term): Stage =>
        t.status === 'skipped' ? 'Skipped' : t.level === null ? 'Not started' : t.held_days >= learnedDays ? 'Learned' : 'Learning';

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
    const filled = groupBy(
        terms.filter((t) => t.status !== 'skipped'),
        topicOf,
    );
    const empty = made.filter((t) => !filled.some(([name]) => name === t.name)).map((t): [string, Term[]] => [t.name, []]);
    const topics = [...filled, ...empty].sort(([a], [b]) => a.localeCompare(b));
    const current = made.find((t) => t.name === topic);
    const inInbox = topic === null ? 0 : (waiting[topic] ?? 0);
    const browsing = topic === null && !query && !stage;

    return (
        <AppLayout>
            <Head title={topic ?? 'Library'} />
            <main className="pt-6">
                {topic === null ? (
                    <div className="flex items-center justify-between gap-4">
                        <h1 className="font-serif text-4xl font-semibold tracking-tight">Library</h1>
                        <Button asChild>
                            <Link href="/topics/new">New topic</Link>
                        </Button>
                    </div>
                ) : (
                    <TopicHeading
                        key={topic}
                        name={topic}
                        topic={current}
                        canEdit={inTopic.length > 0 || inInbox > 0 || current !== undefined}
                        canRemove={inTopic.length === 0 && inInbox === 0}
                    />
                )}
                {status && (
                    <p role="status" className="mt-3 font-medium">
                        {status}
                    </p>
                )}
                {inInbox > 0 && (
                    <p className="mt-3">
                        <Link href="/inbox" className="underline underline-offset-4">
                            {words(inInbox)} to approve in your inbox
                        </Link>
                    </p>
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
                                            {group.length > 0 ? `${learnedIn(group)} of ${group.length} learned` : 'No words yet'}
                                        </span>
                                    </span>
                                    <span className="text-muted-foreground mt-1 line-clamp-2 text-sm">
                                        {group.length > 0
                                            ? group.map((t) => t.term).join(', ')
                                            : waiting[name]
                                              ? `${words(waiting[name])} to approve in your inbox`
                                              : made.find((t) => t.name === name)?.goal}
                                    </span>
                                    {group.length > 0 && (
                                        <Meter value={learnedIn(group)} max={group.length} label={`Learned in ${name}`} className="mt-3" />
                                    )}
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
                        <Button asChild className="mt-4">
                            <Link href={`/topics/new?idea=${encodeURIComponent(search.trim())}`}>Make a topic from this</Link>
                        </Button>
                    </>
                )}
            </main>
        </AppLayout>
    );
}

function TopicHeading({ name, topic, canEdit, canRemove }: { name: string; topic?: Topic; canEdit: boolean; canRemove: boolean }) {
    const [editing, setEditing] = useState(false);
    const form = useForm({ name, goal: topic?.goal ?? '', covers: topic?.covers ?? '' });
    form.transform(({ name: to, goal, covers }) => ({ from: name === NO_TOPIC ? null : name, to, goal, covers }));
    const errors = form.errors as Record<string, string>;

    return (
        <>
            <Link href="/library" className="text-muted-foreground hover:text-foreground text-sm underline underline-offset-4">
                All topics
            </Link>
            {editing ? (
                <form
                    className="mt-2 max-w-2xl space-y-4"
                    onSubmit={(e) => {
                        e.preventDefault();
                        form.patch('/topics', { preserveState: 'errors' });
                    }}
                >
                    <TopicFields
                        values={form.data}
                        errors={{ name: errors.to, goal: errors.goal, covers: errors.covers }}
                        onChange={(field, value) => form.setData(field, value)}
                    />
                    <p className="text-muted-foreground text-sm">
                        New words are chosen to fit these. Use the title of another topic to merge the two.
                    </p>
                    <div className="flex gap-2">
                        <Button disabled={form.processing}>Save</Button>
                        <Button
                            type="button"
                            variant="ghost"
                            onClick={() => {
                                form.reset();
                                form.clearErrors();
                                setEditing(false);
                            }}
                        >
                            Cancel
                        </Button>
                    </div>
                </form>
            ) : (
                <>
                    <div className="mt-2 flex flex-wrap items-baseline gap-x-4">
                        <h1 className="font-serif text-4xl font-semibold tracking-tight">{name}</h1>
                        {canEdit && (
                            <button className="cursor-pointer text-sm underline underline-offset-4" onClick={() => setEditing(true)}>
                                Edit topic
                            </button>
                        )}
                        {topic && canRemove && (
                            <button
                                className="cursor-pointer text-sm underline underline-offset-4"
                                onClick={() => confirm(`Remove the topic "${name}"?`) && router.delete(`/topics/${topic.id}`)}
                            >
                                Remove
                            </button>
                        )}
                    </div>
                    {topic?.goal && <p className="mt-3 max-w-2xl">{topic.goal}</p>}
                    {topic?.covers && <p className="text-muted-foreground mt-1 max-w-2xl text-sm">{topic.covers}</p>}
                </>
            )}
        </>
    );
}

function Row({ term, stage }: { term: Term; stage: Stage }) {
    return (
        <li className="border-t">
            <details className="group">
                <summary className="grid cursor-pointer list-none items-baseline gap-x-6 gap-y-1 py-3 sm:grid-cols-[14rem_minmax(0,1fr)_6rem] [&::-webkit-details-marker]:hidden">
                    <span>
                        <span className="font-serif text-lg font-semibold">{term.term}</span>
                        {term.picture && (
                            <img
                                src={drawingUrl(term.picture)}
                                alt=""
                                loading="lazy"
                                className="mt-1 hidden w-44 rounded group-open:hidden sm:block"
                            />
                        )}
                    </span>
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
            <Picture term={term.term} picture={term.picture} note={term.picture_note} />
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
