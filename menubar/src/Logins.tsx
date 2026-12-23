import { useEffect, useState } from "react";
import * as api from "./api";

const base = (path: string) => path.split("/").pop() || path;

/** Folders whose projects use a Claude login other than the default. */
export function Logins({ onError }: { onError: (message: string) => void }) {
  const [logins, setLogins] = useState<api.Logins | null>(null);
  const [claude, setClaude] = useState("");

  const load = (from: Promise<api.Logins>) => from.then(setLogins, (e) => onError(String(e)));
  useEffect(() => void load(api.listLogins()), []);

  if (!logins || (logins.rules.length === 0 && logins.available.length === 0)) return null;
  const chosen = claude || logins.available[0];

  return (
    <>
      <h2>Claude logins</h2>
      <p className="note">Projects use ~/.claude unless their folder is listed here.</p>
      {logins.rules.map((rule) => (
        <div className="row" key={rule.folder}>
          <span className="note" title={rule.folder}>
            {base(rule.folder)} uses {base(rule.claude)}
          </span>
          <button className="link" aria-label={`Remove ${base(rule.folder)}`} onClick={() => load(api.removeLogin(rule.folder))}>
            Remove
          </button>
        </div>
      ))}
      {chosen && (
        <div className="row">
          <select aria-label="Claude login" value={chosen} onChange={(e) => setClaude(e.target.value)}>
            {logins.available.map((path) => (
              <option key={path} value={path}>
                {base(path)}
              </option>
            ))}
          </select>
          <button className="link" onClick={() => load(api.addLogin(chosen))}>
            Choose a folder for it
          </button>
        </div>
      )}
    </>
  );
}
