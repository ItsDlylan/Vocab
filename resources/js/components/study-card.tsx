import { Picture } from '@/components/picture';
import { Steering } from '@/components/steering';
import { TermPrompt } from '@/components/term-prompt';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { post } from '@/lib/post';
import { type Answered, type Card, type Hint, cueTitle, hintText, verdict } from '@/lib/study';
import { cn } from '@/lib/utils';
import { type FormEvent, useState } from 'react';

/** Name the word from a problem, write a prompt with it, then see the example. */
export function StudyCard({ card, onNext }: { card: Card; onNext: () => void }) {
    const [text, setText] = useState('');
    const [hint, setHint] = useState<Hint | null>(null);
    const [answered, setAnswered] = useState<Answered | null>(null);
    const [mine, setMine] = useState('');
    const [compared, setCompared] = useState(false);
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState('');

    const send = async (work: () => Promise<void>) => {
        setBusy(true);
        setError('');
        await work().catch((e: Error) => setError(e.message));
        setBusy(false);
    };

    const answer = (said: string) =>
        send(async () => {
            const result = await post<Answered | Hint>(`/terms/${card.id}/answer`, { answer: said, hinted: hint !== null });
            if (result.result === 'alternative') {
                setHint(result);
                setText('');
            } else setAnswered(result);
        });

    const compare = (e: FormEvent) => {
        e.preventDefault();
        void send(async () => {
            await post(`/terms/${card.id}/practice`, { body: mine.trim() });
            setCompared(true);
        });
    };

    const problem = error && (
        <p role="alert" className="text-destructive mt-3 text-sm">
            {error}
        </p>
    );

    if (!answered) {
        return (
            <form
                onSubmit={(e) => {
                    e.preventDefault();
                    if (text.trim()) void answer(text.trim());
                }}
            >
                <h1 className="text-muted-foreground">
                    <label htmlFor="answer">{cueTitle(card)}</label>
                </h1>
                <p className="mt-4 font-serif text-3xl leading-snug font-semibold text-balance">{card.cue.text}</p>
                {hint && (
                    <p role="status" className="mt-6 font-medium">
                        {hintText(hint)}
                    </p>
                )}
                <Input
                    id="answer"
                    key={hint ? 'hinted' : 'first'}
                    autoFocus
                    autoComplete="off"
                    autoCapitalize="off"
                    spellCheck={false}
                    maxLength={200}
                    placeholder="Type the word or phrase"
                    className="bg-card mt-6 h-12 text-lg"
                    value={text}
                    onChange={(e) => setText(e.target.value)}
                />
                {problem}
                <div className="mt-4 flex flex-wrap gap-2">
                    <Button disabled={busy || !text.trim()}>Check</Button>
                    <Button type="button" variant="secondary" disabled={busy} onClick={() => answer('')}>
                        {card.is_new ? 'Show me' : "I don't remember"}
                    </Button>
                </div>
            </form>
        );
    }

    const { term, earned, mixed_up } = answered;
    const writing = answered.write && !compared;

    return (
        <>
            <p role="status" className="font-medium">
                {verdict(answered)}
                {earned > 0 && <b className="bg-marker text-marker-foreground ml-2 rounded-sm px-1.5 py-0.5">+{earned} points</b>}
            </p>
            <h1 className={cn('mt-4 font-serif font-semibold tracking-tight text-balance', term.term.length > 16 ? 'text-4xl' : 'text-5xl')}>
                {term.term}
            </h1>
            <p className="text-muted-foreground mt-3 text-sm">{[term.topic, term.category].filter(Boolean).join(', ')}</p>
            <p className="mt-6 text-lg leading-relaxed">{term.definition}</p>
            {mixed_up && (
                <p className="mt-4">
                    You wrote <b className="font-medium">{mixed_up.term}</b>, which is different: {mixed_up.definition}
                </p>
            )}
            {term.picture && (
                <div className="mt-6">
                    <Picture term={term.term} picture={term.picture} note={term.picture_note} />
                </div>
            )}

            {writing ? (
                <form onSubmit={compare} className="mt-8 border-t pt-5">
                    <p className="text-muted-foreground">{card.cue.text}</p>
                    <label htmlFor="mine" className="mt-3 block font-medium">
                        Write the prompt you would send, using "{term.term}"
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
                        <Button disabled={busy || !mine.trim()}>Compare with an example</Button>
                        <Button type="button" variant="ghost" onClick={() => setCompared(true)}>
                            Skip
                        </Button>
                    </div>
                </form>
            ) : (
                <>
                    <dl className="mt-6 space-y-4 border-t pt-5">
                        {mine.trim() && (
                            <div>
                                <dt className="text-muted-foreground text-sm">Yours</dt>
                                <dd className="mt-1 whitespace-pre-wrap">
                                    <TermPrompt prompt={mine.trim()} term={term.term} />
                                </dd>
                            </div>
                        )}
                        {!mine.trim() && term.weak_prompt && (
                            <div>
                                <dt className="text-muted-foreground text-sm">Instead of</dt>
                                <dd className="text-muted-foreground mt-1">{term.weak_prompt}</dd>
                            </div>
                        )}
                        <div>
                            <dt className="text-muted-foreground text-sm">{term.weak_prompt && !mine.trim() ? 'Say' : 'An example'}</dt>
                            <dd className="mt-1">
                                <TermPrompt prompt={term.prompt} term={term.term} />
                            </dd>
                        </div>
                    </dl>
                    {mine.trim() && <p className="mt-4">Does yours say where to apply it, what to leave alone, and how to tell that it worked?</p>}
                    <div className="mt-6">
                        <Steering effect={term.effect} trial={term.trial} />
                    </div>
                    {term.source_url && (
                        <p className="mt-4 text-sm">
                            <a href={term.source_url} target="_blank" rel="noreferrer" className="text-muted-foreground underline underline-offset-4">
                                {term.source_title ?? 'Source'}
                            </a>
                        </p>
                    )}
                    <Button autoFocus className="mt-8" onClick={onNext}>
                        Next
                    </Button>
                </>
            )}
        </>
    );
}
