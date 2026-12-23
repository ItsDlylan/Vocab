import { useEffect, useState } from "react";
import type { Word } from "../../resources/js/lib/study";
import * as api from "./api";
import { Fit, FitActions } from "./Fit";

interface Props {
  term: Word;
  onClose: () => void;
  onUsed: (prompt: string) => Promise<void>;
}

/** Ask the local Claude where a term helps in one of your projects, and where it doesn't. */
export function UseIt({ term, onClose, onUsed }: Props) {
  const [projects, setProjects] = useState<api.Projects | null>(null);
  const [project, setProject] = useState("");
  const [advice, setAdvice] = useState<api.Advice | null>(null);
  const [looking, setLooking] = useState(false);
  const [error, setError] = useState("");

  const load = (from: Promise<api.Projects>) =>
    from.then(
      (p) => {
        setProjects(p);
        setProject(p.last || p.all[0]?.path || "");
      },
      (e) => setError(String(e)),
    );

  useEffect(() => {
    load(api.listProjects());
    // Leaving this screen stops a search nobody will see.
    return () => void api.cancelFind();
  }, []);

  const look = async () => {
    setLooking(true);
    setError("");
    setAdvice(null);
    try {
      setAdvice(await api.findUse(project, term));
    } catch (e) {
      if (e !== "Stopped.") setError(String(e));
    } finally {
      setLooking(false);
    }
  };

  const good = advice?.good_fit;
  const login = projects?.all.find((p) => p.path === project)?.login;

  return (
    <main className="panel">
      <header>
        <span className="count">Use it in a project</span>
        <button className="quiet" onClick={onClose}>
          Back
        </button>
      </header>

      <section className="entry">
        <h1 className="long">{term.term}</h1>

        {!advice && projects && (
          <>
            <p className="definition">
              Claude reads a project and finds one place this word helps, and one where it doesn't. It can't change anything.
            </p>
            {projects.all.length > 0 && (
              <label className="field">
                Project
                <select value={project} disabled={looking} onChange={(e) => setProject(e.target.value)}>
                  {projects.all.map((p) => (
                    <option key={p.path} value={p.path}>
                      {p.name}
                    </option>
                  ))}
                </select>
              </label>
            )}
            {login && <p className="note">Uses your {login} login.</p>}
            {!looking && (
              <button className="link add" onClick={() => load(api.addProject())}>
                Add a folder
              </button>
            )}
            {looking && (
              <p className="hint" role="status">
                Reading the project. This can take a minute or two, and you can close this panel meanwhile.
              </p>
            )}
          </>
        )}

        {error && (
          <p className="error" role="alert">
            {error}
          </p>
        )}

        {advice && (
          <div className="answer">
            <h2>Good fit</h2>
            {good ? (
              <Fit term={term.term} place={good.where} why={good.why} prompt={good.prompt} />
            ) : (
              <p>Nothing in this project truly needs it right now. That's worth knowing too.</p>
            )}
            <h2>Not here</h2>
            <p className="place">{advice.poor_fit.where}</p>
            <p>{advice.poor_fit.why}</p>
            {advice.unsaved && (
              <p className="error" role="alert">
                This wasn't saved to your library. {advice.unsaved}
              </p>
            )}
          </div>
        )}
      </section>

      <footer>
        {looking ? (
          <button onClick={() => api.cancelFind()}>Stop</button>
        ) : good ? (
          <FitActions prompt={good.prompt} onUsed={() => onUsed(good.prompt)} onError={setError} />
        ) : advice ? (
          <button onClick={() => setAdvice(null)}>Try another project</button>
        ) : (
          <button className="primary" disabled={!project} onClick={look}>
            Find a place
          </button>
        )}
      </footer>
    </main>
  );
}
