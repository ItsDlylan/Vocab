import { useEffect, useState } from "react";
import * as api from "./api";

/** Turn the prompt hook and /sharpen on or off. */
export function ClaudeCode({ onError }: { onError: (message: string) => void }) {
  const [on, setOn] = useState<boolean | null>(null);

  useEffect(() => {
    api.claudeConnected().then(setOn, (e) => onError(String(e)));
  }, []);

  const change = async (next: boolean) => {
    setOn(null);
    onError("");
    await api.setClaudeConnected(next).catch((e) => onError(String(e)));
    setOn(await api.claudeConnected().catch(() => false));
  };

  return (
    <>
      <h2>Claude Code</h2>
      <label>
        <span>Notice my words in prompts, and add /sharpen</span>
        <input type="checkbox" disabled={on === null} checked={on ?? false} onChange={(e) => change(e.target.checked)} />
      </label>
      <p className="note">
        Each prompt is checked on this Mac. Vocab saves only the word and the time, never the prompt. Takes effect in new Claude Code sessions.
      </p>
    </>
  );
}
