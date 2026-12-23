import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { type Snapshot, type Suggestion, type Word, fromNow } from "../../resources/js/lib/study";
import * as api from "./api";
import { AskGrok } from "./AskGrok";
import { CardView } from "./CardView";
import { Connect } from "./Connect";
import { DailyFind } from "./Fit";
import { PointsBar } from "./PointsBar";
import { SettingsView } from "./SettingsView";
import { SteerView, TrialView } from "./TrialView";
import { UseIt } from "./UseIt";
import { WordView } from "./WordView";

/** A screen opened over the main one. */
type Screen = { name: "settings" } | { name: "find"; found: Suggestion } | { name: "word" | "test" | "use" | "steer"; word: Word };

export function App() {
  const [snap, setSnap] = useState<Snapshot | null>(null);
  const [server, setServer] = useState<string | null>(null);
  const [screen, setScreen] = useState<Screen | null>(null);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  /** Counts cards shown, so the same word coming back starts fresh. */
  const [turn, setTurn] = useState(0);
  const working = useRef(false);
  const midAnswer = useRef(false);
  const away = useRef(false);
  away.current = screen !== null;

  const run = useCallback(async (action: () => Promise<Snapshot>) => {
    if (working.current) return;
    working.current = true;
    setBusy(true);
    try {
      setSnap(await action());
      setTurn((t) => t + 1);
      midAnswer.current = false;
      setError("");
    } catch (e) {
      setError(String(e));
    } finally {
      working.current = false;
      setBusy(false);
    }
  }, []);

  /** Pick up what is due now, unless you are in the middle of something. */
  const refresh = useCallback(() => {
    if (!midAnswer.current && !away.current) void run(() => api.getSnapshot());
  }, [run]);

  useEffect(() => {
    api.getSettings().then(
      (s) => setServer(s.server),
      (e) => setError(String(e)),
    );
  }, []);

  useEffect(() => {
    if (!server) return;
    refresh();
    const stops = [listen("panel-opened", refresh), listen("suggestion", refresh)];
    return () => stops.forEach((stop) => void stop.then((off) => off()));
  }, [server, refresh]);

  const waiting = snap?.grok.last?.state === "waiting";
  useEffect(() => {
    if (!waiting) return;
    const timer = setInterval(refresh, 20_000);
    return () => clearInterval(timer);
  }, [waiting, refresh]);

  const close = useCallback(() => {
    setScreen(null);
    // Bring in anything that screen saved. A card left halfway may already be answered.
    void run(() => api.getSnapshot());
  }, [run]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      if (screen) close();
      else void api.hidePanel();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [screen, close]);

  switch (screen?.name) {
    case "settings":
      return (
        <SettingsView
          onClose={close}
          onDisconnect={() => {
            setServer("");
            setSnap(null);
            setError("");
            setScreen(null);
          }}
        />
      );
    case "find": {
      const { found } = screen;
      return <DailyFind found={found} onClose={close} onUsed={async () => setSnap(await api.markUsed(found.term_id, found.prompt))} />;
    }
    case "word": {
      const { word } = screen;
      return (
        <WordView word={word} onTest={() => setScreen({ name: "test", word })} onUse={() => setScreen({ name: "use", word })} onClose={close} />
      );
    }
    case "test":
      return <TrialView word={screen.word} onClose={close} />;
    case "steer":
      return <SteerView word={screen.word} onClose={close} />;
    case "use": {
      const { word } = screen;
      return <UseIt term={word} onClose={close} onUsed={async (prompt) => setSnap(await api.markUsed(word.id, prompt))} />;
    }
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

  return (
    <main className="panel">
      <header>
        {snap ? <PointsBar {...snap} /> : <span />}
        <button className="quiet" onClick={() => setScreen({ name: "settings" })}>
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

      {card && (
        <CardView
          key={`${card.id}-${turn}`}
          card={card}
          onStart={() => (midAnswer.current = true)}
          onNext={() => run(() => api.getSnapshot())}
        />
      )}

      {snap && !card && (
        <>
          <section className="entry">
            <h1>Caught up</h1>
            <p className="definition">
              {snap.next_due && `Your next review is ${fromNow(snap.next_due)}. `}
              {snap.paused && snap.started < snap.total && "New words are waiting until you have fewer reviews. "}
              {snap.inbox > 0 && `${snap.inbox} new ${snap.inbox === 1 ? "word is" : "words are"} waiting in your inbox.`}
            </p>
            {(snap.round || snap.suggestion) && (
              <div className="actions">
                {snap.round && (
                  <button onClick={() => setScreen({ name: "steer", word: snap.round! })}>Steer Claude with "{snap.round.term}"</button>
                )}
                {snap.suggestion && (
                  <button onClick={() => setScreen({ name: "find", found: snap.suggestion! })}>
                    Use "{snap.suggestion.term}" in {snap.suggestion.project}
                  </button>
                )}
              </div>
            )}
            <AskGrok grok={snap.grok} busy={busy} onAsk={(topic) => run(() => api.ask(topic, 10))} />
            {snap.recent.length > 0 && (
              <>
                <h2>Studied lately</h2>
                <ul className="recent">
                  {snap.recent.map((word) => (
                    <li key={word.id}>
                      <button className="link" onClick={() => setScreen({ name: "word", word })}>
                        {word.term}
                      </button>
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
    </main>
  );
}
