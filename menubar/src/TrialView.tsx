import { useEffect, useState } from "react";
import { type Card, type Trial, describeTrial } from "../../resources/js/lib/study";
import * as api from "./api";

const pips = (hits: number, tries: number) => Array.from({ length: tries }, (_, i) => <i key={i} className={i < hits ? "hit" : undefined} />);

function Side({ label, prompt, hits, trial, reply }: { label: string; prompt: string; hits?: number; trial?: Trial; reply?: string }) {
  return (
    <div className="side">
      <p className="meta">{label}</p>
      <p>{prompt}</p>
      {trial && hits !== undefined && (
        <>
          <p className="score">
            <strong>
              {hits} of {trial.tries}
            </strong>
            <span className="pips" aria-hidden>
              {pips(hits, trial.tries)}
            </span>
          </p>
          <details>
            <summary>Read the first reply</summary>
            <p className="reply">{reply}</p>
          </details>
        </>
      )}
    </div>
  );
}

/** Send the vague prompt and the precise one to Claude, and count which replies do what the word means. */
export function TrialView({ card, onClose }: { card: Card; onClose: () => void }) {
  const [trial, setTrial] = useState<Trial | null>(card.trial);
  const [running, setRunning] = useState(false);
  const [error, setError] = useState("");

  // Leaving this screen stops a test nobody will see.
  useEffect(() => () => void api.cancelFind(), []);

  const start = async () => {
    setRunning(true);
    setTrial(null);
    setError("");
    try {
      const { unsaved, ...result } = await api.testWord(card);
      setTrial(result);
      if (unsaved) setError(`This result wasn't saved. ${unsaved}`);
    } catch (e) {
      if (e !== "Stopped.") setError(String(e));
    } finally {
      setRunning(false);
    }
  };

  return (
    <main className="panel">
      <header>
        <span className="count">Vague against precise</span>
        <button className="quiet" onClick={onClose}>
          Back
        </button>
      </header>
      <section className="entry answer">
        <h1 className="long">{card.term}</h1>
        {trial && (
          <p className="verdict" role="status">
            {describeTrial(trial)}
          </p>
        )}
        <Side label="Vague" prompt={card.weak_prompt ?? ""} hits={trial?.weak_hits} trial={trial ?? undefined} reply={trial?.weak_reply} />
        <Side label="Precise" prompt={card.prompt} hits={trial?.strong_hits} trial={trial ?? undefined} reply={trial?.strong_reply} />
        <p className="note">
          {running
            ? "Claude is answering each prompt three times. This takes about 15 seconds."
            : `Claude ${trial ? "answered" : "answers"} each prompt three times. A second Claude, not told which is which, ${trial ? "counted" : "counts"} the replies that do what the word means.`}
        </p>
        {error && (
          <p className="error" role="alert">
            {error}
          </p>
        )}
      </section>
      <footer>
        {running ? (
          <button onClick={() => api.cancelFind()}>Stop</button>
        ) : (
          <button className={trial ? undefined : "primary"} onClick={start}>
            {trial ? "Run it again" : "Run the test"}
          </button>
        )}
      </footer>
    </main>
  );
}
