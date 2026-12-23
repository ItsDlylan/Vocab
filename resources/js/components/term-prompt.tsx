import { splitAtTerm } from '@/lib/study';

/** An example prompt with the term marked, as if by a highlighter. */
export function TermPrompt({ prompt, term }: { prompt: string; term: string }) {
    const [before, match, after] = splitAtTerm(prompt, term);
    return (
        <>
            {before}
            {match && <mark className="bg-marker text-marker-foreground -mx-0.5 rounded-sm box-decoration-clone px-0.5">{match}</mark>}
            {after}
        </>
    );
}
