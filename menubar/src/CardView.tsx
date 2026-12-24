import { type FormEvent, useState } from "react";
import { type Answered, type Card, type Hint, cueTitle, hintLines, hintText, nextHint, pictureUrl, verdict } from "../../resources/js/lib/study";
import * as api from "./api";
import { Example } from "./Example";
import { Lesson } from "./Lesson";
import { Recall } from "./Recall";

interface Props {
  card: Card;
  /** Called once something is typed or answered, so the panel doesn't swap the card. */
  onStart: () => void;
  onNext: () => void;
}

export function CardView(props: Props) {
  const { lesson } = props.card;
  return lesson ? <Lesson {...props} word={lesson} /> : <Question {...props} />;
}

/** Name the word from a problem, with hints if needed. Then write a prompt with it, or type it from memory after a miss. */
function Question({ card, onStart, onNext }: Props) {
  const [text, setText] = useState("");
  const [hint, setHint] = useState<Hint | null>(null);
  const [shown, setShown] = useState(0);
  const [wrong, setWrong] = useState(false);
  const [recalling, setRecalling] = useState(false);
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
      const result = await api.answer(card.id, said, shown);
      if (result.result === "alternative") {
        setHint(result);
        setWrong(false);
        setShown(2);
        setText("");
      } else if (result.result === "wrong") {
        setWrong(true);
        setShown(nextHint(card, shown) ?? 2);
        setText("");
      } else setAnswered(result);
    });

  const more = nextHint(card, shown);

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
          <div role="status">
            {wrong && <p className="hinted">That isn't it. Here is a hint.</p>}
            {(hint ? [hintText(hint)] : hintLines(card, shown)).map((line) => (
              <p className="hinted" key={line}>
                {line}
              </p>
            ))}
          </div>
          <input
            id="answer"
            className="typed"
            key={shown}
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
          {more ? (
            <button
              type="button"
              disabled={busy}
              onClick={() => {
                onStart();
                setWrong(false);
                setShown(more);
              }}
            >
              Give me a hint
            </button>
          ) : (
            <button type="button" disabled={busy} onClick={() => answer("")}>
              Show me the word
            </button>
          )}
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
  const missed = answered.result === "miss";

  if (recalling) {
    return <Recall cue={card.cue.text} term={term.term} busy={busy} error={error} onDone={onNext} onLook={() => setRecalling(false)} />;
  }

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
      {pictureUrl(term) && (
        <figure>
          <img src={pictureUrl(term)!} alt={`Picture of ${term.term}`} />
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
        <button className="primary" autoFocus onClick={missed ? () => setRecalling(true) : onNext}>
          {missed ? "Hide it and type it" : "Next"}
        </button>
      </footer>
    </>
  );
}
