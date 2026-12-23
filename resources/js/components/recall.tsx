import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { typedWord } from '@/lib/study';
import { type FormEvent, useState } from 'react';

/** Type a word that was just shown, with the word out of sight. */
export function Recall({ cue, term, busy, onDone, onLook }: { cue: string; term: string; busy: boolean; onDone: () => void; onLook: () => void }) {
    const [text, setText] = useState('');
    const [missed, setMissed] = useState(false);

    const check = (e: FormEvent) => {
        e.preventDefault();
        if (typedWord(text, term)) onDone();
        else {
            setMissed(true);
            setText('');
        }
    };

    return (
        <form onSubmit={check}>
            <h1 className="text-muted-foreground">
                <label htmlFor="recall">Type the word from memory</label>
            </h1>
            <p className="mt-4 font-serif text-3xl leading-snug font-semibold text-balance">{cue}</p>
            {missed && (
                <p role="status" className="mt-6 font-medium">
                    That isn't it. Look at the word again, then type it.
                </p>
            )}
            <Input
                id="recall"
                autoFocus
                autoComplete="off"
                autoCapitalize="off"
                spellCheck={false}
                maxLength={200}
                className="bg-card mt-6 h-12 text-lg"
                value={text}
                onChange={(e) => setText(e.target.value)}
            />
            <div className="mt-4 flex flex-wrap gap-2">
                <Button disabled={busy || !text.trim()}>Check</Button>
                <Button type="button" variant="secondary" onClick={onLook}>
                    Look again
                </Button>
            </div>
        </form>
    );
}
