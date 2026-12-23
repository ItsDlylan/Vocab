import { type FormEvent, useState } from "react";
import type { Snapshot } from "../../resources/js/lib/study";
import * as api from "./api";

export function Connect({ onConnected }: { onConnected: (first: Snapshot, server: string) => void }) {
  const [server, setServer] = useState("");
  const [key, setKey] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);

  const submit = async (e: FormEvent) => {
    e.preventDefault();
    setBusy(true);
    try {
      onConnected(await api.connect(server, key), server);
    } catch (e) {
      setError(String(e));
      setBusy(false);
    }
  };

  return (
    <form className="panel" onSubmit={submit}>
      <section className="entry">
        <h1 className="long">Connect Vocab</h1>
        <p className="definition">In the web app, open Settings, then Connections, and create a menu bar key.</p>
        <label className="field">
          Address
          <input required placeholder="https://" value={server} onChange={(e) => setServer(e.target.value)} />
        </label>
        <label className="field">
          Key
          <input required type="password" autoComplete="off" value={key} onChange={(e) => setKey(e.target.value)} />
        </label>
        {error && (
          <p className="error" role="alert">
            {error}
          </p>
        )}
      </section>
      <footer>
        <button type="button" onClick={() => api.quit()}>
          Quit
        </button>
        <button className="primary" disabled={busy}>
          {busy ? "Connecting" : "Connect"}
        </button>
      </footer>
    </form>
  );
}
