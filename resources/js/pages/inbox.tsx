import { AskGrok } from '@/components/ask-grok';
import InputError from '@/components/input-error';
import { Picture } from '@/components/picture';
import { TermPrompt } from '@/components/term-prompt';
import { Button } from '@/components/ui/button';
import AppLayout from '@/layouts/app-layout';
import { type GrokStatus, type Word } from '@/lib/study';
import { type SharedData } from '@/types';
import { Head, Link, router, useForm, usePage } from '@inertiajs/react';

type Term = Pick<Word, 'id' | 'term' | 'topic' | 'category' | 'definition' | 'effect' | 'picture' | 'picture_note' | 'weak_prompt' | 'prompt'>;

export default function Inbox({ terms, grok, topics: known }: { terms: Term[]; grok: GrokStatus; topics: string[] }) {
    const { status } = usePage<SharedData>().props;
    const form = useForm({ list: '' });
    const decide = (ids: number[], to: 'active' | 'skipped') => router.patch('/terms', { ids, status: to }, { preserveScroll: true });
    const topics = [...new Set(terms.map((t) => t.topic))];

    return (
        <AppLayout>
            <Head title="Inbox" />
            <main className="max-w-3xl pt-6">
                <h1 className="font-serif text-4xl font-semibold tracking-tight">Inbox</h1>
                <p className="text-muted-foreground mt-3">
                    {terms.length > 0 ? 'Words you approve join your daily rotation.' : 'Nothing to approve. New lists from your Grok bot land here.'}
                </p>
                {status && (
                    <p role="status" className="mt-3 font-medium">
                        {status}
                    </p>
                )}

                <AskGrok grok={grok} topics={known} />

                {topics.map((topic) => {
                    const group = terms.filter((t) => t.topic === topic);
                    return (
                        <section key={topic ?? ''} className="mt-10">
                            <div className="flex flex-wrap items-center justify-between gap-3">
                                <h2 className="text-lg font-medium">{topic ?? 'No topic'}</h2>
                                <Button
                                    size="sm"
                                    onClick={() =>
                                        decide(
                                            group.map((t) => t.id),
                                            'active',
                                        )
                                    }
                                >
                                    Approve all {group.length}
                                </Button>
                            </div>
                            <ul className="mt-3">
                                {group.map((term) => (
                                    <li key={term.id} className="grid gap-4 border-t py-5 sm:grid-cols-[minmax(0,1fr)_auto]">
                                        <div>
                                            <h3 className="font-serif text-xl font-semibold">{term.term}</h3>
                                            <p className="mt-1">{term.definition}</p>
                                            {term.picture && (
                                                <div className="mt-3">
                                                    <Picture term={term.term} picture={term.picture} note={term.picture_note} />
                                                </div>
                                            )}
                                            {term.effect && (
                                                <p className="mt-2">
                                                    <span className="text-muted-foreground text-sm">What it gets the model to do: </span>
                                                    {term.effect}
                                                </p>
                                            )}
                                            <p className="text-muted-foreground mt-2 text-sm">
                                                <TermPrompt prompt={term.prompt} term={term.term} />
                                            </p>
                                        </div>
                                        <div className="flex items-start gap-2">
                                            <Button
                                                size="sm"
                                                variant="ghost"
                                                aria-label={`Skip ${term.term}`}
                                                onClick={() => decide([term.id], 'skipped')}
                                            >
                                                Skip
                                            </Button>
                                            <Button
                                                size="sm"
                                                variant="secondary"
                                                aria-label={`Approve ${term.term}`}
                                                onClick={() => decide([term.id], 'active')}
                                            >
                                                Approve
                                            </Button>
                                        </div>
                                    </li>
                                ))}
                            </ul>
                        </section>
                    );
                })}

                <form
                    className="mt-12 border-t pt-6"
                    onSubmit={(e) => {
                        e.preventDefault();
                        form.post('/inbox', { preserveScroll: true, onSuccess: () => form.reset() });
                    }}
                >
                    <label htmlFor="list" className="font-medium">
                        Paste a list
                    </label>
                    <p id="list-help" className="text-muted-foreground mt-1 text-sm">
                        For lists you already have. To skip this step,{' '}
                        <Link href="/settings/connections" className="underline underline-offset-4">
                            connect your Grok bot
                        </Link>
                        .
                    </p>
                    <textarea
                        id="list"
                        aria-describedby="list-help"
                        rows={6}
                        required
                        value={form.data.list}
                        onChange={(e) => form.setData('list', e.target.value)}
                        className="border-input bg-card focus-visible:outline-ring mt-3 w-full rounded-md border px-3 py-2 font-mono text-sm focus-visible:outline-2"
                    />
                    <InputError message={form.errors.list} className="mt-1" />
                    <Button className="mt-3" disabled={form.processing}>
                        Add to inbox
                    </Button>
                </form>
            </main>
        </AppLayout>
    );
}
