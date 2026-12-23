import InputError from '@/components/input-error';
import { TopicFields } from '@/components/topic-fields';
import { Button } from '@/components/ui/button';
import AppLayout from '@/layouts/app-layout';
import { Head, Link, router, useForm } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

interface Option {
    name: string;
    goal: string;
    covers: string;
    examples: string[];
}

interface Props {
    /** What to start from, such as a search that found nothing. */
    idea: string;
    /** The last idea sent to Grok. */
    draft: { id: number; idea: string; options: Option[] | null; state: 'waiting' | 'answered' | 'late' } | null;
    /** Whether Grok can be asked. */
    connected: boolean;
}

export default function NewTopic({ idea, draft, connected }: Props) {
    const rough = useForm({ idea: idea || (draft?.idea ?? '') });
    const topic = useForm<{ name: string; goal: string; covers: string; count: number | null }>({
        name: '',
        goal: '',
        covers: '',
        count: connected ? 10 : null,
    });
    const [writing, setWriting] = useState(!connected);
    const title = useRef<HTMLHeadingElement>(null);
    const waiting = draft?.state === 'waiting';

    useEffect(() => {
        if (!waiting) return;
        const timer = setInterval(() => router.reload({ only: ['draft'] }), 5000);
        return () => clearInterval(timer);
    }, [waiting]);

    const fill = (from: Omit<Option, 'examples'>) => {
        topic.setData((data) => ({ ...data, name: from.name, goal: from.goal, covers: from.covers }));
        topic.clearErrors();
        setWriting(true);
        // After the form is on the page.
        setTimeout(() => title.current?.focus());
    };
    const takeAsTitle = () => fill({ name: rough.data.idea.trim().slice(0, 120), goal: '', covers: '' });

    return (
        <AppLayout>
            <Head title="New topic" />
            <main className="max-w-3xl pt-6">
                <Link href="/library" className="text-muted-foreground hover:text-foreground text-sm underline underline-offset-4">
                    All topics
                </Link>
                <h1 className="mt-2 font-serif text-4xl font-semibold tracking-tight">New topic</h1>

                <form
                    className="mt-6"
                    onSubmit={(e) => {
                        e.preventDefault();
                        if (connected) rough.post('/topics/shape', { preserveScroll: true, preserveState: true });
                        else takeAsTitle();
                    }}
                >
                    <label htmlFor="idea" className="font-medium">
                        What do you want words for?
                    </label>
                    <p id="idea-help" className="text-muted-foreground mt-1 text-sm">
                        {connected
                            ? 'A rough idea is enough. Grok turns it into three specific topics to choose from.'
                            : 'Words are generated for the exact title, so name the kind of work.'}
                    </p>
                    <textarea
                        id="idea"
                        aria-describedby="idea-help"
                        autoFocus
                        required
                        rows={2}
                        maxLength={500}
                        placeholder="making water look good in my game"
                        value={rough.data.idea}
                        onChange={(e) => rough.setData('idea', e.target.value)}
                        className="border-input bg-card focus-visible:outline-ring mt-3 w-full rounded-md border px-3 py-2 focus-visible:outline-2"
                    />
                    <InputError message={(rough.errors as Record<string, string>).grok ?? rough.errors.idea} className="mt-1" />
                    <div className="mt-3 flex flex-wrap gap-2">
                        {connected && <Button disabled={rough.processing || waiting}>{rough.processing ? 'Asking' : 'Suggest topics'}</Button>}
                        <Button
                            type={connected ? 'button' : 'submit'}
                            variant={connected ? 'ghost' : 'default'}
                            disabled={!rough.data.idea.trim()}
                            onClick={connected ? takeAsTitle : undefined}
                        >
                            Use this as the title
                        </Button>
                    </div>
                </form>

                {!connected && (
                    <p className="mt-6">
                        <Link href="/settings/connections" className="underline underline-offset-4">
                            Connect your Grok bot
                        </Link>{' '}
                        to have it suggest topics and find the words.
                    </p>
                )}

                <p role="status" className="text-muted-foreground mt-4 text-sm">
                    {waiting && `Grok is working on "${draft.idea}". This can take a few minutes.`}
                    {draft?.state === 'late' && "Grok hasn't answered. Check the bot's chat, then ask again."}
                </p>

                {draft?.options && (
                    <section className="mt-6">
                        <h2 className="text-lg font-medium">Topics for "{draft.idea}"</h2>
                        <ul className="mt-3 space-y-3">
                            {draft.options.map((option) => (
                                <li key={option.name} className="bg-card rounded-md border px-4 py-3">
                                    <div className="flex items-start justify-between gap-4">
                                        <h3 className="font-serif text-xl font-semibold">{option.name}</h3>
                                        <Button size="sm" variant="secondary" aria-label={`Use ${option.name}`} onClick={() => fill(option)}>
                                            Use this
                                        </Button>
                                    </div>
                                    <p className="mt-1">{option.goal}</p>
                                    <p className="text-muted-foreground mt-1 text-sm">{option.covers}</p>
                                    <p className="mt-2 text-sm">Such as {option.examples.join(', ')}</p>
                                </li>
                            ))}
                        </ul>
                    </section>
                )}

                {writing && (
                    <form
                        className="mt-10 space-y-4 border-t pt-6"
                        onSubmit={(e) => {
                            e.preventDefault();
                            topic.post('/topics');
                        }}
                    >
                        <h2 ref={title} tabIndex={-1} className="text-lg font-medium outline-none">
                            Title and description
                        </h2>
                        <p className="text-muted-foreground text-sm">Every word is chosen to fit these. You can change them later.</p>
                        <TopicFields values={topic.data} errors={topic.errors} onChange={(field, value) => topic.setData(field, value)} />
                        {connected && (
                            <label className="block text-sm font-medium">
                                Words to ask Grok for
                                <select
                                    className="border-input bg-card mt-1 block h-9 rounded-md border px-2"
                                    value={topic.data.count ?? ''}
                                    onChange={(e) => topic.setData('count', e.target.value ? Number(e.target.value) : null)}
                                >
                                    <option value="">None yet</option>
                                    {[5, 10, 15, 20].map((n) => (
                                        <option key={n}>{n}</option>
                                    ))}
                                </select>
                            </label>
                        )}
                        <Button disabled={topic.processing}>{topic.processing ? 'Creating' : 'Create topic'}</Button>
                    </form>
                )}
            </main>
        </AppLayout>
    );
}
