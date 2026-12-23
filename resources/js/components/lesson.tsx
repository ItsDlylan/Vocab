import { Picture } from '@/components/picture';
import { Recall } from '@/components/recall';
import { Steering } from '@/components/steering';
import { TermPrompt } from '@/components/term-prompt';
import { Button } from '@/components/ui/button';
import { post } from '@/lib/post';
import { type Card, type Word } from '@/lib/study';
import { cn } from '@/lib/utils';
import { type FormEvent, useState } from 'react';

/** Teach a new word: read it, type it from memory, then use it. */
export function Lesson({ card, word, onNext }: { card: Card; word: Word; onNext: () => void }) {
    const [step, setStep] = useState<'read' | 'recall' | 'use'>('read');
    const [mine, setMine] = useState('');
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState('');

    const send = async (work: () => Promise<void>) => {
        setBusy(true);
        setError('');
        await work().catch((e: Error) => setError(e.message));
        setBusy(false);
    };

    const learned = () =>
        send(async () => {
            await post(`/terms/${card.id}/learn`, {});
            setStep('use');
        });

    const keep = (e: FormEvent) => {
        e.preventDefault();
        void send(async () => {
            await post(`/terms/${card.id}/practice`, { body: mine.trim() });
            onNext();
        });
    };

    const problem = error && (
        <p role="alert" className="text-destructive mt-3 text-sm">
            {error}
        </p>
    );

    if (step === 'recall') {
        return (
            <>
                <Recall cue={card.cue.text} term={word.term} busy={busy} onDone={learned} onLook={() => setStep('read')} />
                {problem}
            </>
        );
    }

    if (step === 'use') {
        return (
            <form onSubmit={keep}>
                <h1 className="font-serif text-4xl font-semibold tracking-tight">{word.term}</h1>
                <p className="mt-4 text-lg">{word.definition}</p>
                <label htmlFor="mine" className="mt-8 block font-medium">
                    Write one line about your own project, using "{word.term}"
                </label>
                <textarea
                    id="mine"
                    autoFocus
                    rows={3}
                    maxLength={5000}
                    value={mine}
                    onChange={(e) => setMine(e.target.value)}
                    className="border-input bg-card focus-visible:outline-ring mt-2 w-full rounded-md border px-3 py-2 focus-visible:outline-2"
                />
                {problem}
                <div className="mt-3 flex flex-wrap gap-2">
                    <Button disabled={busy || !mine.trim()}>Save and continue</Button>
                    <Button type="button" variant="ghost" onClick={onNext}>
                        Skip
                    </Button>
                </div>
            </form>
        );
    }

    return (
        <>
            <p className="text-muted-foreground">New word</p>
            <h1 className={cn('mt-4 font-serif font-semibold tracking-tight text-balance', word.term.length > 16 ? 'text-4xl' : 'text-5xl')}>
                {word.term}
            </h1>
            <p className="mt-6 text-lg leading-relaxed">{word.definition}</p>
            <div className="mt-6">
                <Picture word={word} />
            </div>
            <dl className="mt-6 space-y-4 border-t pt-5">
                {word.situation && (
                    <div>
                        <dt className="text-muted-foreground text-sm">When to use it</dt>
                        <dd className="mt-1">{word.situation}</dd>
                    </div>
                )}
                {word.weak_prompt && (
                    <div>
                        <dt className="text-muted-foreground text-sm">Instead of</dt>
                        <dd className="text-muted-foreground mt-1">{word.weak_prompt}</dd>
                    </div>
                )}
                <div>
                    <dt className="text-muted-foreground text-sm">{word.weak_prompt ? 'Say' : 'An example'}</dt>
                    <dd className="mt-1">
                        <TermPrompt prompt={word.prompt} term={word.term} />
                    </dd>
                </div>
            </dl>
            <div className="mt-6">
                <Steering effect={word.effect} trial={word.trial} />
            </div>
            <Button autoFocus className="mt-8" onClick={() => setStep('recall')}>
                Hide it and type it
            </Button>
        </>
    );
}
