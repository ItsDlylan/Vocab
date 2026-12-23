import { CopyButton } from '@/components/copy-button';
import { PointsBar } from '@/components/points-bar';
import { Steering } from '@/components/steering';
import { TermPrompt } from '@/components/term-prompt';
import { Button } from '@/components/ui/button';
import AppLayout from '@/layouts/app-layout';
import { type Card, type Snapshot, type Suggestion, days, describeRequest, fromNow } from '@/lib/study';
import { cn } from '@/lib/utils';
import { Head, Link, router } from '@inertiajs/react';
import { useEffect, useState } from 'react';

export default function Today(snapshot: Snapshot) {
    const { card, learned, total, streak, recent, inbox, next_due, started, grok, suggestion, points } = snapshot;

    return (
        <AppLayout>
            <Head title="Today" />
            <div className="grid gap-12 pt-6 lg:grid-cols-[minmax(0,1fr)_16rem] lg:gap-16 lg:pt-12">
                <main className="max-w-xl">
                    {card ? (
                        <StudyCard key={`${card.id}-${card.mode}`} card={card} />
                    ) : (
                        <>
                            <h1 className="font-serif text-5xl font-semibold tracking-tight">Caught up</h1>
                            <p className="mt-5 text-lg">
                                {next_due && `Your next review is ${fromNow(next_due)}. `}
                                {started < total ? 'Now go use one in a real prompt.' : "You've started every word you have."}
                            </p>
                            {started < total && (
                                <Button className="mt-8" onClick={() => router.get('/today', { extra: 1 })}>
                                    Learn another word
                                </Button>
                            )}
                        </>
                    )}
                    {suggestion && <ProjectUse suggestion={suggestion} />}
                </main>

                <aside className="space-y-8 text-sm">
                    <PointsBar points={points} />
                    <section>
                        <p className="font-serif text-3xl font-semibold">{days(streak)}</p>
                        <p className="text-muted-foreground mt-1">
                            {streak > 0 ? 'in a row using a word for real' : 'Use a word in a real prompt to start a streak'}
                        </p>
                    </section>
                    <p className="text-muted-foreground">
                        {learned} of {total} learned
                    </p>
                    {grok.last?.state === 'waiting' ? (
                        <p role="status">{describeRequest(grok)}</p>
                    ) : (
                        inbox === 0 && (
                            <p>
                                <Link href="/inbox" className="underline underline-offset-4">
                                    Ask Grok for more words
                                </Link>
                            </p>
                        )
                    )}
                    {inbox > 0 && (
                        <p>
                            <Link href="/inbox" className="underline underline-offset-4">
                                {inbox} new {inbox === 1 ? 'word' : 'words'} to approve
                            </Link>
                        </p>
                    )}
                    {recent.length > 0 && (
                        <section>
                            <h2 className="font-medium">Used one today?</h2>
                            <ul className="mt-2">
                                {recent.map((term) => (
                                    <li key={term.id} className="flex min-h-10 items-center justify-between gap-3 border-t">
                                        <span className="min-w-0 truncate" title={term.term}>
                                            {term.term}
                                        </span>
                                        {term.used_today ? (
                                            <span className="text-muted-foreground shrink-0">Used today</span>
                                        ) : (
                                            <button
                                                className="shrink-0 cursor-pointer underline underline-offset-4"
                                                aria-label={`Mark ${term.term} as used`}
                                                onClick={() =>
                                                    router.post(`/terms/${term.id}/used`, {}, { preserveScroll: true, preserveState: true })
                                                }
                                            >
                                                Used it
                                            </button>
                                        )}
                                    </li>
                                ))}
                            </ul>
                        </section>
                    )}
                </aside>
            </div>
        </AppLayout>
    );
}

function ProjectUse({ suggestion }: { suggestion: Suggestion }) {
    const { term_id, term, project, place, why, prompt } = suggestion;

    return (
        <section className="mt-14 border-t pt-6">
            <h2 className="text-lg font-medium">
                Use "{term}" in {project}
            </h2>
            <p className="text-muted-foreground mt-1 text-sm break-words">{place}</p>
            <p className="mt-3">{why}</p>
            <p className="bg-card mt-3 rounded-md border px-3 py-2">
                <TermPrompt prompt={prompt} term={term} />
            </p>
            <div className="mt-3 flex flex-wrap gap-2">
                <CopyButton text={prompt} label="Copy prompt" />
                <Button
                    size="sm"
                    onClick={() => router.post(`/terms/${term_id}/used`, { body: prompt }, { preserveScroll: true, preserveState: true })}
                >
                    I used it
                </Button>
            </div>
        </section>
    );
}

function StudyCard({ card }: { card: Card }) {
    const [revealed, setRevealed] = useState(card.mode === 'new');
    const [picked, setPicked] = useState<string | null>(null);
    const [practice, setPractice] = useState('');
    const [busy, setBusy] = useState(false);

    const answer = (knew: boolean) =>
        router.post(
            `/terms/${card.id}/review`,
            { knew, practice },
            { onStart: () => setBusy(true), onFinish: () => setBusy(false), preserveScroll: true },
        );

    useEffect(() => {
        const onKey = (e: KeyboardEvent) => {
            const typing = e.target instanceof HTMLTextAreaElement || e.target instanceof HTMLButtonElement;
            if (e.key === ' ' && !typing && !revealed && card.mode === 'recall') {
                e.preventDefault();
                setRevealed(true);
            }
        };
        window.addEventListener('keydown', onKey);
        return () => window.removeEventListener('keydown', onKey);
    }, [revealed, card.mode]);

    if (card.mode === 'name' && !revealed) {
        return (
            <>
                <h1 className="text-muted-foreground text-sm">Name that term</h1>
                <p className="mt-4 font-serif text-3xl leading-snug font-semibold text-balance">{card.definition}</p>
                <div className="mt-8 grid gap-2 sm:grid-cols-2">
                    {card.choices.map((choice) => (
                        <Button
                            key={choice}
                            variant="secondary"
                            className="h-auto min-h-12 justify-start text-left whitespace-normal"
                            onClick={() => {
                                setPicked(choice);
                                setRevealed(true);
                            }}
                        >
                            {choice}
                        </Button>
                    ))}
                </div>
            </>
        );
    }

    const group = [card.topic, card.category].filter(Boolean).join(', ');

    return (
        <>
            {picked && (
                <p role="status" className="mb-4 font-medium">
                    {picked === card.term ? 'Right.' : `Not quite. You picked "${picked}".`}
                </p>
            )}
            <h1 className={cn('font-serif font-semibold tracking-tight text-balance', card.term.length > 16 ? 'text-4xl' : 'text-5xl')}>
                {card.term}
            </h1>
            <p className="text-muted-foreground mt-3 text-sm">
                {card.mode === 'new' && 'New. '}
                {group}
            </p>

            {!revealed ? (
                <>
                    <p className="mt-8 text-lg">Say what it means, then check yourself.</p>
                    <Button className="mt-8" onClick={() => setRevealed(true)}>
                        Show meaning
                    </Button>
                </>
            ) : (
                <>
                    <p className="mt-6 text-lg leading-relaxed">{card.definition}</p>
                    <dl className="mt-6 space-y-4 border-t pt-5">
                        {card.weak_prompt && (
                            <div>
                                <dt className="text-muted-foreground text-sm">Instead of</dt>
                                <dd className="text-muted-foreground mt-1">{card.weak_prompt}</dd>
                            </div>
                        )}
                        <div>
                            <dt className="text-muted-foreground text-sm">{card.weak_prompt ? 'Say' : 'In a prompt'}</dt>
                            <dd className="mt-1">
                                <TermPrompt prompt={card.prompt} term={card.term} />
                            </dd>
                        </div>
                    </dl>
                    <div className="mt-6">
                        <Steering effect={card.effect} trial={card.trial} />
                    </div>
                    {card.source_url && (
                        <p className="mt-4 text-sm">
                            <a href={card.source_url} target="_blank" rel="noreferrer" className="text-muted-foreground underline underline-offset-4">
                                {card.source_title ?? 'Source'}
                            </a>
                        </p>
                    )}

                    <label htmlFor="practice" className="mt-8 block text-sm font-medium">
                        Now write one of your own <span className="text-muted-foreground font-normal">(optional, +15 points)</span>
                    </label>
                    <textarea
                        id="practice"
                        rows={3}
                        maxLength={5000}
                        value={practice}
                        onChange={(e) => setPractice(e.target.value)}
                        className="border-input bg-card focus-visible:outline-ring mt-2 w-full rounded-md border px-3 py-2 focus-visible:outline-2"
                    />

                    <div className="mt-4 flex flex-wrap gap-2">
                        {picked ? (
                            <Button disabled={busy} onClick={() => answer(picked === card.term)}>
                                Next
                            </Button>
                        ) : (
                            <>
                                <Button variant="secondary" disabled={busy} onClick={() => answer(false)}>
                                    {card.mode === 'new' ? 'New to me' : 'Still learning'}
                                </Button>
                                <Button disabled={busy} onClick={() => answer(true)}>
                                    {card.mode === 'new' ? 'I know this one' : 'Knew it'}
                                </Button>
                            </>
                        )}
                    </div>
                </>
            )}
        </>
    );
}
