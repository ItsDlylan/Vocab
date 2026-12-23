import { useEffect, useState } from "react";
import { type Card, describeTrial, splitAtTerm } from "../../resources/js/lib/study";

interface Props {
  card: Card;
  busy: boolean;
  /** Look for a place to use the term in a project. */
  onUse: () => void;
  /** Test the word on Claude. */
  onTest: () => void;
  onProgress: (active: boolean) => void;
  onAnswer: (knew: boolean) => void;
}

export function CardView({ card, busy, onUse, onTest, onProgress, onAnswer }: Props) {
  const [revealed, setRevealed] = useState(card.mode === "new");
  const [picked, setPicked] = useState<string | null>(null);
  const [before, match, after] = splitAtTerm(card.prompt, card.term);
  const isNew = card.mode === "new";
  const naming = card.mode === "name" && !revealed;

  const reveal = (choice: string | null = null) => {
    setPicked(choice);
    setRevealed(true);
    onProgress(true);
  };

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.repeat || e.metaKey || e.ctrlKey || busy) return;
      const number = Number(e.key);
      if (naming) {
        const choice = card.choices[number - 1];
        if (choice) reveal(choice);
      } else if (e.key === " " && !(e.target instanceof HTMLButtonElement)) {
        e.preventDefault();
        if (!revealed) reveal();
        else if (picked) onAnswer(picked === card.term);
      } else if (revealed && !picked && (number === 1 || number === 2)) {
        onAnswer(number === 2);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  if (naming) {
    return (
      <section className="entry">
        <h2 className="meta">Name that term</h2>
        <p className="clue">{card.definition}</p>
        <div className="choices">
          {card.choices.map((choice, i) => (
            <button key={choice} onClick={() => reveal(choice)}>
              {choice} <kbd>{i + 1}</kbd>
            </button>
          ))}
        </div>
      </section>
    );
  }

  return (
    <>
      <section className="entry">
        {picked && (
          <p className="verdict" role="status">
            {picked === card.term ? "Right." : `Not quite. You picked "${picked}".`}
          </p>
        )}
        <h1 className={card.term.length > 14 ? "long" : undefined}>{card.term}</h1>
        <p className="meta">
          {isNew && "New. "}
          {card.category ?? card.topic}
        </p>
        {revealed ? (
          <div className="answer">
            <p className="definition">{card.definition}</p>
            {card.effect && (
              <div className="effect">
                <p className="meta">What it gets the model to do</p>
                <p>{card.effect}</p>
              </div>
            )}
            {card.weak_prompt && (
              <button className="link test" onClick={onTest}>
                {card.trial ? describeTrial(card.trial) : "Test it on Claude"}
              </button>
            )}
            <dl>
              {card.weak_prompt && (
                <>
                  <dt>Instead of</dt>
                  <dd className="weak">{card.weak_prompt}</dd>
                </>
              )}
              <dt>{card.weak_prompt ? "Say" : "In a prompt"}</dt>
              <dd>
                {before}
                {match && <mark>{match}</mark>}
                {after}
              </dd>
            </dl>
            <button className="link" onClick={onUse}>
              Use it in a project
            </button>
          </div>
        ) : (
          <p className="hint">Say what it means, then check yourself.</p>
        )}
      </section>
      <footer>
        {!revealed ? (
          <button className="primary" onClick={() => reveal()}>
            Show meaning <kbd>space</kbd>
          </button>
        ) : picked ? (
          <button className="primary" disabled={busy} onClick={() => onAnswer(picked === card.term)}>
            Next <kbd>space</kbd>
          </button>
        ) : (
          <>
            <button disabled={busy} onClick={() => onAnswer(false)}>
              {isNew ? "New to me" : "Still learning"} <kbd>1</kbd>
            </button>
            <button className="primary" disabled={busy} onClick={() => onAnswer(true)}>
              {isNew ? "I know it" : "Knew it"} <kbd>2</kbd>
            </button>
          </>
        )}
      </footer>
    </>
  );
}
