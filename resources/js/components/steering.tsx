import { type Trial, describeTrial } from '@/lib/study';

/** What a word gets a model to do, and the result of testing it on Claude. */
export function Steering({ effect, trial }: { effect: string | null; trial: Trial | null }) {
    if (!effect && !trial) return null;

    return (
        <div className="border-marker border-l-3 pl-4">
            {effect && (
                <>
                    <p className="text-muted-foreground text-sm">What it gets the model to do</p>
                    <p className="mt-1">{effect}</p>
                </>
            )}
            {trial && (
                <details className="mt-3 text-sm">
                    <summary className="cursor-pointer">
                        <b className="font-medium">{describeTrial(trial)}</b>{' '}
                        <span className="underline underline-offset-4">Compare the replies</span>
                    </summary>
                    <div className="mt-3 space-y-4">
                        <Reply label="Vague request" hits={trial.vague_hits} tries={trial.tries} text={trial.vague_reply} />
                        <Reply label="With the word added" hits={trial.word_hits} tries={trial.tries} text={trial.word_reply} />
                        <Reply label="With its meaning written out instead" hits={trial.plain_hits} tries={trial.tries} text={trial.plain_reply} />
                    </div>
                    <p className="text-muted-foreground mt-2">
                        {trial.tries} replies each from Claude {trial.model}, which is a small sample. A second Claude counted them without knowing
                        which request they came from. It judged what Claude wrote, not how the result would look.
                    </p>
                </details>
            )}
        </div>
    );
}

function Reply({ label, hits, tries, text }: { label: string; hits: number; tries: number; text: string }) {
    return (
        <div className="min-w-0">
            <p className="font-medium">
                {label}: {hits} of {tries}
            </p>
            <pre className="bg-card mt-1 max-h-48 overflow-auto rounded-md border p-3 text-xs whitespace-pre-wrap">{text}</pre>
        </div>
    );
}
