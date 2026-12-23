import { type FormEvent, useState } from "react";
import { type Answered, type Card, type Hint, cueTitle, drawingUrl, hintText, verdict } from "../../resources/js/lib/study";
import * as api from "./api";
import { Example } from "./Example";

interface Props {
  card: Card;
  /** Called once something is typed or answered, so the panel doesn't swap the card. */
  onStart: () => void;
  onNext: () => void;
}

/** Name the word from a problem, write a prompt with it, then see the example. */
export function CardView({ card, onStart, onNext }: Props) {
  const [text, setText] = useState("");
  const [hint, setHint] = useState<Hint | null>(null);
  const [answered, setAnswered] = useState<Answered | null>(null);
  const [mine, setMine] = useState("");
  const [compared, setCompared] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  const send = async (work: () => Promise<void>) => {
    onStart();
    setBusy(true);
    setError("");
    await work().catch((e) => setError(String(e)));
    setBusy(false);
  };

  const answer = (said: string) =>
    send(async () => {
      const result = await api.answer(card.id, said, hint !== null);
      if (result.result === "alternative") {
        setHint(result);
        setText("");
      } else setAnswered(result);
    });

  const compare = (e: FormEvent) => {
    e.preventDefault();
    void send(async () => {
      await api.practice(card.id, mine.trim());
      setCompared(true);
    });
  };

  const problem = error && (
    <p className="error" role="alert">
      {error}
    </p>
  );

  if (!answered) {
    return (
      <form
        className="card"
        onSubmit={(e) => {
          e.preventDefault();
          if (text.trim()) void answer(text.trim());
        }}
      >
        <section className="entry">
          <h1 className="meta plain">
            <label htmlFor="answer">{cueTitle(card)}</label>
          </h1>
          <p className="clue">{card.cue.text}</p>
          {hint && (
            <p className="hinted" role="status">
              {hintText(hint)}
            </p>
          )}
          <input
            id="answer"
            className="typed"
            key={hint ? "hinted" : "first"}
            autoFocus
            autoComplete="off"
            autoCapitalize="off"
            autoCorrect="off"
            spellCheck={false}
            maxLength={200}
            placeholder="Type the word or phrase"
            value={text}
            onChange={(e) => {
              onStart();
              setText(e.target.value);
            }}
          />
          {problem}
        </section>
        <footer>
          <button type="button" disabled={busy} onClick={() => answer("")}>
            {card.is_new ? "Show me" : "I don't remember"}
          </button>
          <button className="primary" disabled={busy || !text.trim()}>
            Check
          </button>
        </footer>
      </form>
    );
  }

  const { term, earned, mixed_up } = answered;
  const writing = answered.write && !compared;
  const own = mine.trim();
  const top = (
    <>
      <p className="verdict" role="status">
        {verdict(answered)}
        {earned > 0 && <b className="earned">+{earned} points</b>}
      </p>
      <h1 className={term.term.length > 14 ? "long" : undefined}>{term.term}</h1>
      <p className="definition">{term.definition}</p>
      {mixed_up && (
        <p className="definition">
          You wrote <b>{mixed_up.term}</b>, which is different: {mixed_up.definition}
        </p>
      )}
      {term.picture && (
        <figure>
          <img src={drawingUrl(term.picture)} alt={`Drawing of ${term.term}`} />
          {term.picture_note && <figcaption>{term.picture_note}</figcaption>}
        </figure>
      )}
    </>
  );

  if (writing) {
    return (
      <form className="card" onSubmit={compare}>
        <section className="entry">
          {top}
          <div className="write">
            <p className="weak">{card.cue.text}</p>
            <label htmlFor="mine">Write the prompt you would send</label>
            <textarea id="mine" autoFocus rows={3} maxLength={5000} value={mine} onChange={(e) => setMine(e.target.value)} />
          </div>
          {problem}
        </section>
        <footer>
          <button type="button" onClick={() => setCompared(true)}>
            Skip
          </button>
          <button className="primary" disabled={busy || !own}>
            Compare
          </button>
        </footer>
      </form>
    );
  }

  return (
    <>
      <section className="entry answer">
        {top}
        <dl>
          {own && (
            <>
              <dt>Yours</dt>
              <dd>
                <Example prompt={own} term={term.term} />
              </dd>
            </>
          )}
          {!own && term.weak_prompt && (
            <>
              <dt>Instead of</dt>
              <dd className="weak">{term.weak_prompt}</dd>
            </>
          )}
          <dt>{!own && term.weak_prompt ? "Say" : "An example"}</dt>
          <dd>
            <Example prompt={term.prompt} term={term.term} />
          </dd>
        </dl>
        {own && <p>Does yours say where to apply it, what to leave alone, and how to tell that it worked?</p>}
        {term.effect && (
          <div className="effect">
            <p className="meta">What it gets the model to do</p>
            <p>{term.effect}</p>
          </div>
        )}
      </section>
      <footer>
        <button className="primary" autoFocus onClick={onNext}>
          Next
        </button>
      </footer>
    </>
  );
}
