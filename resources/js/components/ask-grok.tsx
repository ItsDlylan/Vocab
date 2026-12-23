import InputError from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { type GrokStatus, describeRequest } from '@/lib/study';
import { Link, router, useForm } from '@inertiajs/react';
import { useEffect } from 'react';

interface Props {
    grok: GrokStatus;
    /** Topics to offer while typing one. */
    topics?: string[];
    /** Ask about this topic only, without a field for it. */
    about?: string;
}

/** Request words from the Grok bot, and watch for them to arrive. */
export function AskGrok({ grok, topics = [], about }: Props) {
    const form = useForm({ topic: '', count: 10 });
    form.transform((data) => ({ ...data, topic: about ?? data.topic }));
    const waiting = grok.last?.state === 'waiting';

    useEffect(() => {
        if (!waiting) return;
        const timer = setInterval(() => router.reload({ only: ['terms', 'grok', 'topics', 'waiting', 'inboxCount'] }), 5000);
        return () => clearInterval(timer);
    }, [waiting]);

    if (!grok.connected) {
        return (
            <p className="mt-6">
                Want words on demand?{' '}
                <Link href="/settings/connections" className="underline underline-offset-4">
                    Let Vocab ask your Grok bot
                </Link>
                .
            </p>
        );
    }

    return (
        <section className="mt-8" aria-label="Ask Grok for words">
            {!waiting && (
                <form
                    className="flex flex-wrap items-end gap-2"
                    onSubmit={(e) => {
                        e.preventDefault();
                        form.post('/inbox/ask', { preserveScroll: true, onSuccess: () => form.reset() });
                    }}
                >
                    {about === undefined && (
                        <>
                            {' '}
                            <label className="min-w-0 flex-1 basis-60 text-sm font-medium">
                                Topic <span className="text-muted-foreground font-normal">(leave empty and Grok picks)</span>
                                <Input
                                    list="known-topics"
                                    maxLength={120}
                                    className="bg-card mt-1"
                                    value={form.data.topic}
                                    onChange={(e) => form.setData('topic', e.target.value)}
                                />
                            </label>
                            <datalist id="known-topics">
                                {topics.map((topic) => (
                                    <option key={topic} value={topic} />
                                ))}
                            </datalist>
                        </>
                    )}
                    <label className="text-sm font-medium">
                        Words
                        <select
                            className="border-input bg-card mt-1 block h-9 rounded-md border px-2"
                            value={form.data.count}
                            onChange={(e) => form.setData('count', Number(e.target.value))}
                        >
                            {[5, 10, 15, 20].map((n) => (
                                <option key={n}>{n}</option>
                            ))}
                        </select>
                    </label>
                    <Button disabled={form.processing}>{form.processing ? 'Asking' : about ? 'Ask Grok for words' : 'Ask Grok'}</Button>
                </form>
            )}
            <InputError message={(form.errors as Record<string, string>).grok ?? form.errors.topic} className="mt-2" />
            <p role="status" className="text-muted-foreground mt-2 text-sm">
                {describeRequest(grok)}
            </p>
        </section>
    );
}
