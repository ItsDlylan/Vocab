import { useEffect, useState } from "react";
import * as api from "./api";
import { ClaudeCode } from "./ClaudeCode";
import { Logins } from "./Logins";

export function SettingsView({ onClose, onDisconnect }: { onClose: () => void; onDisconnect: () => void }) {
  const [settings, setSettings] = useState<api.Settings | null>(null);
  const [error, setError] = useState("");

  const [projects, setProjects] = useState<api.Projects["all"]>([]);
  const [checking, setChecking] = useState(false);

  const load = () => api.getSettings().then(setSettings, (e) => setError(String(e)));
  useEffect(() => {
    void load();
    api.listProjects().then((p) => setProjects(p.all), (e) => setError(String(e)));
  }, []);

  const check = async () => {
    setChecking(true);
    setError("");
    await api.checkNow().catch((e) => setError(String(e)));
    await load();
    setChecking(false);
  };

  const change = async (part: Partial<api.Settings>) => {
    const next = { ...settings!, ...part };
    setSettings(next);
    try {
      await api.saveSettings(next);
      setError("");
    } catch (e) {
      setError(String(e));
      await load(); // Show what is really in effect.
    }
  };

  return (
    <main className="panel">
      <header>
        <span className="count">Settings</span>
        <button className="quiet" onClick={onClose}>
          Done
        </button>
      </header>
      {error && (
        <p className="error" role="alert">
          {error}
        </p>
      )}
      <section className="settings">
        {settings && (
          <>
            <label>
              <span>Remind me</span>
              <select value={settings.reminder_hours} onChange={(e) => change({ reminder_hours: Number(e.target.value) })}>
                <option value={0}>Never</option>
                <option value={1}>Every hour</option>
                <option value={2}>Every 2 hours</option>
                <option value={4}>Every 4 hours</option>
              </select>
            </label>
            <p className="note">Reminders arrive between 9 am and 9 pm.</p>
            <label>
              <span>Show how many are due in the menu bar</span>
              <input
                type="checkbox"
                checked={settings.due_in_menu_bar}
                onChange={(e) => change({ due_in_menu_bar: e.target.checked })}
              />
            </label>
            <label>
              <span>Open at login</span>
              <input
                type="checkbox"
                checked={settings.launch_at_login}
                onChange={(e) => change({ launch_at_login: e.target.checked })}
              />
            </label>
            <h2>Daily check</h2>
            <p className="note">Once a day, Claude looks for a place to use a word you can recall but haven't used much.</p>
            <label>
              <span>Project</span>
              <select
                value={settings.daily ? settings.project : ""}
                disabled={checking}
                onChange={(e) => change(e.target.value ? { daily: true, project: e.target.value } : { daily: false })}
              >
                <option value="">Off</option>
                {projects.map((p) => (
                  <option key={p.path} value={p.path}>
                    {p.name}
                  </option>
                ))}
              </select>
            </label>
            {settings.daily && settings.project && settings.server && (
              <div className="row">
                <span className="note" role="status">
                  {checking ? "Claude is reading the project. This can take a minute or two." : settings.last_check}
                </span>
                {!checking && (
                  <button className="link" onClick={check}>
                    Check now
                  </button>
                )}
              </div>
            )}
            {settings.server && <ClaudeCode onError={setError} />}
            <Logins onError={setError} />
            {settings.server && (
              <div className="row">
                <span className="note">Connected to {settings.server}</span>
                <button
                  className="link"
                  onClick={() => api.disconnect().then(onDisconnect, (e) => setError(String(e)))}
                >
                  Disconnect
                </button>
              </div>
            )}
          </>
        )}
      </section>
      <footer>
        <button onClick={() => api.quit()}>Quit Vocab</button>
        <button onClick={() => api.openWeb()} disabled={!settings?.server}>
          Open Vocab
        </button>
      </footer>
    </main>
  );
}
