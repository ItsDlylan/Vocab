import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { type Card, type Snapshot, type Suggestion, fromNow } from "../../resources/js/lib/study";
import * as api from "./api";
import { AskGrok } from "./AskGrok";
import { CardView } from "./CardView";
import { Connect } from "./Connect";
import { DailyFind } from "./Fit";
import { PointsBar } from "./PointsBar";
import { SettingsView } from "./SettingsView";
import { TrialView } from "./TrialView";
import { UseIt } from "./UseIt";

export function App() {
  const [snap, setSnap] = useState<Snapshot | null>(null);
  const [server, setServer] = useState<string | null>(null);
  const [using, setUsing] = useState<api.TermInfo | null>(null);
  const [testing, setTesting] = useState<Card | null>(null);
  const [found, setFound] = useState<Suggestion | null>(null);
  const [showSettings, setShowSettings] = useState(false);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const working = useRef(false);
  const midAnswer = useRef(false);
  const away = useRef(false);
  away.current = using !== null || found !== null || testing !== null;

  const run = useCallback(async (action: () => Promise<Snapshot>) => {
    if (working.current) return;
    working.current = true;
    setBusy(true);
    try {
      setSnap(await action());
      setError("");
    } catch (e) {
      setError(String(e));
    } finally {
      working.current = false;
      setBusy(false);
    }
  }, []);

  useEffect(() => {
    api.getSettings().then(
      (s) => setServer(s.server),
      (e) => setError(String(e)),
    );
  }, []);

  useEffect(() => {
    if (!server) return;
    run(() => api.getSnapshot());
    // Pick up what is due now, unless you are in the middle of a card.
    const stop = listen("panel-opened", () => {
      if (!midAnswer.current && !away.current) run(() => api.getSnapshot());
    });
    const stopFinds = listen("suggestion", () => {
      if (!midAnswer.current && !away.current) run(() => api.getSnapshot());
    });
    return () => {
      void stop.then((off) => off());
      void stopFinds.then((off) => off());
    };
  }, [server, run]);

  const waiting = snap?.grok.last?.state === "waiting";
  useEffect(() => {
    if (!waiting) return;
    const timer = setInterval(() => {
      if (!midAnswer.current && !away.current) run(() => api.getSnapshot());
    }, 20_000);
    return () => clearInterval(timer);
  }, [waiting, run]);

  const closeTest = () => {
    setTesting(null);
    // Bring in the saved result and its points. Past the daily limit, only `true` brings this card back.
    run(() => api.getSnapshot(true));
  };

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      if (showSettings) setShowSettings(false);
      else if (away.current) {
        setUsing(null);
        setFound(null);
        if (testing) closeTest();
      } else api.hidePanel();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [showSettings, testing]);

  if (testing) return <TrialView card={testing} onClose={closeTest} />;

  if (found) {
    return (
      <DailyFind
        found={found}
        onClose={() => setFound(null)}
        onUsed={async () => setSnap(await api.markUsed(found.term_id, found.prompt))}
      />
    );
  }

  if (using) {
    return (
      <UseIt
        term={using}
        onClose={() => setUsing(null)}
        onUsed={async (prompt) => setSnap(await api.markUsed(using.id, prompt))}
      />
    );
  }

  if (showSettings) {
    return (
      <SettingsView
        onClose={() => setShowSettings(false)}
        onDisconnect={() => {
          setServer("");
          setSnap(null);
          setError("");
          setShowSettings(false);
        }}
      />
    );
  }

  if (server === "") {
    return (
      <Connect
        onConnected={(first, address) => {
          setSnap(first);
          setServer(address);
        }}
      />
    );
  }

  const card = snap?.card;
  const used = card && snap.recent.find((t) => !t.used_today);

  return (
    <main className="panel">
      <header>
        {snap ? <PointsBar points={snap.points} streak={snap.streak} /> : <span />}
        <button className="quiet" onClick={() => setShowSettings(true)}>
          Settings
        </button>
      </header>

      {error && (
        <div className="error" role="alert">
          {error}{" "}
          <button className="link" onClick={() => run(() => api.getSnapshot())}>
            Try again
          </button>
        </div>
      )}

      {snap?.suggestion && (
        <button className="find" onClick={() => setFound(snap.suggestion)}>
          Use "{snap.suggestion.term}" in {snap.suggestion.project}
        </button>
      )}

      {card && (
        <CardView
          key={`${card.id}-${card.mode}`}
          card={card}
          busy={busy}
          onUse={() => setUsing(card)}
          onTest={() => setTesting(card)}
          onProgress={(active) => (midAnswer.current = active)}
          onAnswer={(knew) => {
            midAnswer.current = false;
            run(() => api.review(card.id, knew));
          }}
        />
      )}

      {snap && !card && (
        <>
          <section className="entry">
            <h1>Caught up</h1>
            <p className="definition">
              {snap.next_due && `Your next review is ${fromNow(snap.next_due)}. `}
              {snap.inbox > 0 && `${snap.inbox} new ${snap.inbox === 1 ? "word is" : "words are"} waiting in your inbox.`}
            </p>
            <AskGrok grok={snap.grok} busy={busy} onAsk={(topic) => run(() => api.ask(topic, 10))} />
            {snap.recent.length > 0 && (
              <>
                <h2>Used one today?</h2>
                <ul className="recent">
                  {snap.recent.map((term) => (
                    <li key={term.id}>
                      <span>{term.term}</span>
                      {term.used_today ? (
                        <span className="count">Used today</span>
                      ) : (
                        <button className="link" disabled={busy} onClick={() => run(() => api.markUsed(term.id))}>
                          Used it
                        </button>
                      )}
                    </li>
                  ))}
                </ul>
              </>
            )}
          </section>
          <footer>
            <button onClick={() => api.openWeb()}>Open Vocab</button>
            {snap.started < snap.total && (
              <button className="primary" disabled={busy} onClick={() => run(() => api.getSnapshot(true))}>
                Learn another
              </button>
            )}
          </footer>
        </>
      )}

      {used && (
        <p className="nudge">
          Used "{used.term}" today?{" "}
          <button className="link" disabled={busy} onClick={() => run(() => api.markUsed(used.id))}>
            Used it
          </button>
        </p>
      )}
    </main>
  );
}
