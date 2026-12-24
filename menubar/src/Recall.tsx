import { type FormEvent, useState } from "react";
import { typedWord } from "../../resources/js/lib/study";

interface Props {
  cue: string;
  term: string;
  busy: boolean;
  error: string;
  onDone: () => void;
  onLook: () => void;
}

/** Type a word that was just shown, with the word out of sight. */
export function Recall({ cue, term, busy, error, onDone, onLook }: Props) {
  const [text, setText] = useState("");
  const [missed, setMissed] = useState(false);

  const check = (e: FormEvent) => {
    e.preventDefault();
    if (typedWord(text, term)) onDone();
    else {
      setMissed(true);
      setText("");
    }
  };

  return (
    <form className="card" onSubmit={check}>
      <section className="entry">
        <h1 className="meta plain">
          <label htmlFor="recall">Type the word from memory</label>
        </h1>
        <p className="clue">{cue}</p>
        {missed && (
          <p className="hinted" role="status">
            That isn't it. Look at the word again, then type it.
          </p>
        )}
        <input
          id="recall"
          className="typed"
          autoFocus
          autoComplete="off"
          autoCapitalize="off"
          autoCorrect="off"
          spellCheck={false}
          maxLength={200}
          value={text}
          onChange={(e) => setText(e.target.value)}
        />
        {error && (
          <p className="error" role="alert">
            {error}
          </p>
        )}
      </section>
      <footer>
        <button type="button" onClick={onLook}>
          Look again
        </button>
        <button className="primary" disabled={busy || !text.trim()}>
          Check
        </button>
      </footer>
    </form>
  );
}
