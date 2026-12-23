import { type Word, describeTrial, drawingUrl } from "../../resources/js/lib/study";
import { Example } from "./Example";

/** Everything about a word you have studied. */
export function WordView({ word, onTest, onUse, onClose }: { word: Word; onTest: () => void; onUse: () => void; onClose: () => void }) {
  return (
    <main className="panel">
      <header>
        <span className="count">{word.category ?? word.topic}</span>
        <button className="quiet" onClick={onClose}>
          Back
        </button>
      </header>
      <section className="entry answer">
        <h1 className={word.term.length > 14 ? "long" : undefined}>{word.term}</h1>
        <p className="definition">{word.definition}</p>
        {word.picture && (
          <figure>
            <img src={drawingUrl(word.picture)} alt={`Drawing of ${word.term}`} />
            {word.picture_note && <figcaption>{word.picture_note}</figcaption>}
          </figure>
        )}
        {word.held_days > 0 && (
          <p className="stat">
            Recalled after {word.held_days} {word.held_days === 1 ? "day" : "days"}
          </p>
        )}
        <dl>
          {word.weak_prompt && (
            <>
              <dt>Instead of</dt>
              <dd className="weak">{word.weak_prompt}</dd>
            </>
          )}
          <dt>{word.weak_prompt ? "Say" : "In a prompt"}</dt>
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
        <div className="actions">
          {word.weak_prompt && <button onClick={onTest}>{word.trial ? `Tested on Claude: ${describeTrial(word.trial)}` : "Test it on Claude"}</button>}
          <button onClick={onUse}>Use it in a project</button>
        </div>
      </section>
    </main>
  );
}
