import { splitAtTerm } from "../../resources/js/lib/study";

/** A prompt with the word marked, as if by a highlighter. */
export function Example({ prompt, term }: { prompt: string; term: string }) {
  const [before, match, after] = splitAtTerm(prompt, term);
  return (
    <>
      {before}
      {match && <mark>{match}</mark>}
      {after}
    </>
  );
}
