import { useState } from "react";
import { type GrokStatus, describeRequest } from "../../resources/js/lib/study";

/** Request ten words from the Grok bot. They land in the inbox for approval. */
export function AskGrok({ grok, busy, onAsk }: { grok: GrokStatus; busy: boolean; onAsk: (topic: string) => void }) {
  const [topic, setTopic] = useState("");
  if (!grok.connected) return null;
  if (grok.last?.state === "waiting") return <p className="ask" role="status">{describeRequest(grok)}</p>;

  return (
    <form
      className="ask"
      onSubmit={(e) => {
        e.preventDefault();
        onAsk(topic.trim());
      }}
    >
      <label className="field">
        Get 10 more words about
        <span className="ask-row">
          <input maxLength={120} placeholder="Grok picks" value={topic} onChange={(e) => setTopic(e.target.value)} />
          <button disabled={busy}>Ask Grok</button>
        </span>
      </label>
    </form>
  );
}
