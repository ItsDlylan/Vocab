import { useState } from "react";
import { type Suggestion, splitAtTerm } from "../../resources/js/lib/study";

/** Where a term helps in a project, and the prompt to send. */
export function Fit({ term, place, why, prompt }: { term: string; place: string; why: string; prompt: string }) {
  const [before, match, after] = splitAtTerm(prompt, term);
  return (
    <>
      <p className="place">{place}</p>
      <p>{why}</p>
      <p className="try">
        {before}
        {match && <mark>{match}</mark>}
        {after}
      </p>
    </>
  );
}

interface ActionProps {
  prompt: string;
  onUsed: () => Promise<void>;
  onError: (message: string) => void;
}

export function FitActions({ prompt, onUsed, onError }: ActionProps) {
  const [copied, setCopied] = useState(false);
  const [used, setUsed] = useState(false);

  return (
    <>
      <button
        onClick={() =>
          navigator.clipboard.writeText(prompt).then(
            () => setCopied(true),
            () => onError("Couldn't copy. Select the prompt and copy it instead."),
          )
        }
      >
        {copied ? "Copied" : "Copy prompt"}
      </button>
      <button
        className="primary"
        disabled={used}
        onClick={() => {
          setUsed(true);
          onUsed().catch((e) => {
            setUsed(false);
            onError(String(e));
          });
        }}
      >
        {used ? "Saved to your streak" : "I used it"}
      </button>
    </>
  );
}

/** What the daily check found. */
export function DailyFind({ found, onClose, onUsed }: { found: Suggestion; onClose: () => void; onUsed: () => Promise<void> }) {
  const [error, setError] = useState("");
  return (
    <main className="panel">
      <header>
        <span className="count">Found in {found.project}</span>
        <button className="quiet" onClick={onClose}>
          Back
        </button>
      </header>
      <section className="entry">
        <h1 className="long">{found.term}</h1>
        <div className="answer">
          <Fit {...found} />
        </div>
        {error && (
          <p className="error" role="alert">
            {error}
          </p>
        )}
      </section>
      <footer>
        <FitActions prompt={found.prompt} onUsed={onUsed} onError={setError} />
      </footer>
    </main>
  );
}
