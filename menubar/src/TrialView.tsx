import { type FormEvent, useEffect, useState } from "react";
import { type Trial, type Word, describeTrial } from "../../resources/js/lib/study";
import * as api from "./api";
import { Example } from "./Example";

/** One line steers best when it is short enough to be about one thing. */
const MAX_WORDS = 25;

const SMALL = "A second Claude counts the replies that do it, without knowing which is which. It judges what Claude wrote, not how the result would look.";

function Side({ label, prompt, hits, tries, reply }: { label: string; prompt?: string; hits?: number; tries?: number; reply?: string }) {
  return (
    <div className="side">
      <p className="meta">{label}</p>
      {prompt && <p>{prompt}</p>}
      {tries !== undefined && hits !== undefined && (
        <>
          <p className="score">
            <strong>
              {hits} of {tries}
            </strong>
            <span className="pips" aria-hidden>
              {tries <= 9 && Array.from({ length: tries }, (_, i) => <i key={i} className={i < hits ? "hit" : undefined} />)}
            </span>
          </p>
          <details>
            <summary>Read a reply</summary>
            <p className="reply">{reply}</p>
          </details>
        </>
      )}
    </div>
  );
}

/** Run something on Claude, stopping it if this screen closes. */
function useClaude<T extends { unsaved: string | null }>(first: Omit<T, "unsaved"> | null, work: () => Promise<T>) {
  const [result, setResult] = useState(first);
  const [running, setRunning] = useState(false);
  const [error, setError] = useState("");
  useEffect(() => () => void api.cancelFind(), []);

  const start = async () => {
    setRunning(true);
    setError("");
    try {
      const done = await work();
      setResult(done);
      if (done.unsaved) setError(`This result wasn't saved. ${done.unsaved}`);
    } catch (e) {
      if (e !== "Stopped.") setError(String(e));
    } finally {
      setRunning(false);
    }
  };
  return { result, running, error, start };
}

const Problem = ({ text }: { text: string }) =>
  text ? (
    <p className="error" role="alert">
      {text}
    </p>
  ) : null;

/** Send a vague request alone, with the word, and with its meaning, and count which replies do it. */
export function TrialView({ word, onClose }: { word: Word; onClose: () => void }) {
  const [before] = useState(word.trial);
  const { result, running, error, start } = useClaude<Trial & { unsaved: string | null }>(before, () => api.testWord(word));
  const shown = (hits?: number, reply?: string) => ({ hits, reply, tries: result?.tries });

  return (
    <main className="panel">
      <header>
        <span className="count">Test on Claude</span>
        <button className="quiet" onClick={onClose}>
          Back
        </button>
      </header>
      <section className="entry answer">
        <h1 className="long">{word.term}</h1>
        {result && (
          <p className="verdict" role="status">
            {describeTrial(result)}
          </p>
        )}
        <Side label="The vague request" prompt={word.weak_prompt ?? ""} {...shown(result?.vague_hits, result?.vague_reply)} />
        <Side label={`The same, plus "Apply this: ${word.term}"`} {...shown(result?.word_hits, result?.word_reply)} />
        <Side label="The same, plus its meaning written out" {...shown(result?.plain_hits, result?.plain_reply)} />
        <p className="note">
          {running ? "Claude is answering each one three times. This takes about 20 seconds." : `Three replies each is a small sample. ${SMALL}`}
        </p>
        <Problem text={error} />
      </section>
      <footer>
        {running ? (
          <button onClick={() => api.cancelFind()}>Stop</button>
        ) : (
          <button className={result ? undefined : "primary"} onClick={start}>
            {result ? "Run three more" : "Run the test"}
          </button>
        )}
      </footer>
    </main>
  );
}

/** Once a day: write one line, and see whether it steers Claude better than the vague request. */
export function SteerView({ word, onClose }: { word: Word; onClose: () => void }) {
  const [own, setOwn] = useState("");
  const { result, running, error, start } = useClaude<api.Round & { unsaved: string | null }>(null, () => api.steer(word, own.trim()));
  const count = own.trim().split(/\s+/).filter(Boolean).length;

  const submit = (e: FormEvent) => {
    e.preventDefault();
    void start();
  };

  return (
    <main className="panel">
      <header>
        <span className="count">Steer Claude</span>
        <button className="quiet" onClick={onClose}>
          Back
        </button>
      </header>
      <form className="card" onSubmit={submit}>
        <section className="entry answer">
          <h1 className="long">{word.term}</h1>
          <p className="definition">{word.definition}</p>
          <Side label="The vague request" prompt={word.weak_prompt ?? ""} hits={result?.vague_hits} tries={result?.tries} reply={result?.vague_reply} />
          {running || result ? (
            <>
              <Side label="Yours" prompt={own.trim()} hits={result?.hits} tries={result?.tries} reply={result?.reply} />
              <div className="side">
                <p className="meta">An example to compare with</p>
                <p>
                  <Example prompt={word.prompt} term={word.term} />
                </p>
              </div>
              <p className="note" role="status">
                {running ? "Claude is answering each one three times. This takes about 15 seconds." : `Three replies each is a small sample. ${SMALL}`}
              </p>
            </>
          ) : (
            <div className="write">
              <label htmlFor="own">Write one line that gets Claude to do this</label>
              <textarea id="own" autoFocus rows={3} maxLength={400} value={own} onChange={(e) => setOwn(e.target.value)} />
              <p className="note">
                {count} of {MAX_WORDS} words
              </p>
            </div>
          )}
          <Problem text={error} />
        </section>
        <footer>
          {running ? (
            <button type="button" onClick={() => api.cancelFind()}>
              Stop
            </button>
          ) : result ? (
            <button type="button" className="primary" onClick={onClose}>
              Done
            </button>
          ) : (
            <button className="primary" disabled={count === 0 || count > MAX_WORDS}>
              Send to Claude
            </button>
          )}
        </footer>
      </form>
    </main>
  );
}
