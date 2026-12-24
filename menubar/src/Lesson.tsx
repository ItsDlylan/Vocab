import { type FormEvent, useState } from "react";
import { type Card, type Word, pictureUrl } from "../../resources/js/lib/study";
import * as api from "./api";
import { Example } from "./Example";
import { Recall } from "./Recall";

interface Props {
  card: Card;
  word: Word;
  onStart: () => void;
  onNext: () => void;
}

/** Teach a new word: read it, type it from memory, then use it. */
export function Lesson({ card, word, onStart, onNext }: Props) {
  const [step, setStep] = useState<"read" | "recall" | "use">("read");
  const [mine, setMine] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  const send = async (work: () => Promise<void>) => {
    setBusy(true);
    setError("");
    await work().catch((e) => setError(String(e)));
    setBusy(false);
  };

  const learned = () =>
    send(async () => {
      await api.learn(card.id);
      setStep("use");
    });

  const keep = (e: FormEvent) => {
    e.preventDefault();
    void send(async () => {
      await api.practice(card.id, mine.trim());
      onNext();
    });
  };

  const title = <h1 className={word.term.length > 14 ? "long" : undefined}>{word.term}</h1>;

  if (step === "recall") {
    return <Recall cue={card.cue.text} term={word.term} busy={busy} error={error} onDone={learned} onLook={() => setStep("read")} />;
  }

  if (step === "use") {
    return (
      <form className="card" onSubmit={keep}>
        <section className="entry">
          {title}
          <p className="definition">{word.definition}</p>
          <div className="write">
            <label htmlFor="mine">Write one line about your own project, using "{word.term}"</label>
            <textarea id="mine" autoFocus rows={3} maxLength={5000} value={mine} onChange={(e) => setMine(e.target.value)} />
          </div>
          {error && (
            <p className="error" role="alert">
              {error}
            </p>
          )}
        </section>
        <footer>
          <button type="button" onClick={onNext}>
            Skip
          </button>
          <button className="primary" disabled={busy || !mine.trim()}>
            Save
          </button>
        </footer>
      </form>
    );
  }

  return (
    <>
      <section className="entry answer">
        <p className="verdict">New word</p>
        {title}
        <p className="definition">{word.definition}</p>
        {pictureUrl(word) && (
          <figure>
            <img src={pictureUrl(word)!} alt={`Picture of ${word.term}`} />
            {word.picture_note && <figcaption>{word.picture_note}</figcaption>}
          </figure>
        )}
        <dl>
          {word.situation && (
            <>
              <dt>When to use it</dt>
              <dd>{word.situation}</dd>
            </>
          )}
          {word.weak_prompt && (
            <>
              <dt>Instead of</dt>
              <dd className="weak">{word.weak_prompt}</dd>
            </>
          )}
          <dt>{word.weak_prompt ? "Say" : "An example"}</dt>
          <dd>
            <Example prompt={word.prompt} term={word.term} />
          </dd>
        </dl>
        {word.effect && (
          <div className="effect">
            <p className="meta">What it gets the model to do</p>
            <p>{word.effect}</p>
          </div>
        )}
      </section>
      <footer>
        <button
          className="primary"
          autoFocus
          onClick={() => {
            onStart();
            setStep("recall");
          }}
        >
          Hide it and type it
        </button>
      </footer>
    </>
  );
}
