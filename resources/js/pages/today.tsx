import { CopyButton } from '@/components/copy-button';
import { Score } from '@/components/points-bar';
import { StudyCard } from '@/components/study-card';
import { TermPrompt } from '@/components/term-prompt';
import { Button } from '@/components/ui/button';
import AppLayout from '@/layouts/app-layout';
import { type Snapshot, type Suggestion, describeRequest, fromNow } from '@/lib/study';
import { Head, Link, router } from '@inertiajs/react';

export default function Today(snapshot: Snapshot) {
    const { card, total, inbox, next_due, started, grok, suggestion, paused, round } = snapshot;

    return (
        <AppLayout>
            <Head title="Today" />
            <div className="grid gap-12 pt-6 lg:grid-cols-[minmax(0,1fr)_16rem] lg:gap-16 lg:pt-12">
                <main className="max-w-xl">
                    {card ? (
                        <StudyCard card={card} onNext={() => router.visit('/today')} />
                    ) : (
                        <>
                            <h1 className="font-serif text-5xl font-semibold tracking-tight">Caught up</h1>
                            <p className="mt-5 text-lg">
                                {next_due && `Your next review is ${fromNow(next_due)}. `}
                                {started < total && paused && 'New words are waiting until you have fewer reviews.'}
                                {started === total && "You've started every word you have."}
                            </p>
                            {round && <p className="mt-3">Open the menu bar app to steer Claude with "{round.term}" today.</p>}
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
                    <Score {...snapshot} />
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
