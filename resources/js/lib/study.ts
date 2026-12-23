// Shared by the web app and the menu bar app (menubar/src).

export interface Card {
    id: number;
    term: string;
    topic: string | null;
    category: string | null;
    definition: string;
    /** What the word gets a model to do that the vague prompt doesn't. */
    effect: string | null;
    trial: Trial | null;
    weak_prompt: string | null;
    prompt: string;
    source_title: string | null;
    source_url: string | null;
    /** new: first look. recall: see the term, think of the meaning. name: see the meaning, pick the term. */
    mode: 'new' | 'recall' | 'name';
    choices: string[];
}

/** The vague prompt against the precise one, on a real Claude. */
export interface Trial {
    model: string;
    tries: number;
    /** How many replies did what the word means. */
    weak_hits: number;
    strong_hits: number;
    weak_reply: string;
    strong_reply: string;
}

export interface Points {
    total: number;
    level: number;
    /** Points since this level began, out of `needed` for the next one. */
    into: number;
    needed: number;
}

export function describeTrial({ weak_hits, strong_hits, tries }: Trial): string {
    const gain = strong_hits - weak_hits;
    if (gain > 0) return `The word took Claude from ${weak_hits} of ${tries} to ${strong_hits} of ${tries}.`;
    if (gain < 0) return `The vague prompt did better this time, ${weak_hits} of ${tries} to ${strong_hits}.`;
    if (weak_hits === tries) return 'Claude did this without the word too.';
    return `The word made no difference this time: ${strong_hits} of ${tries} both ways.`;
}

export interface Snapshot {
    card: Card | null;
    learned: number;
    started: number;
    total: number;
    inbox: number;
    streak: number;
    next_due: string | null;
    recent: { id: number; term: string; used_today: boolean }[];
    grok: GrokStatus;
    points: Points;
    /** Today's find from the menu bar app's daily check, until it is used. */
    suggestion: Suggestion | null;
}

/** A place in a project where Claude found a use for a term. */
export interface Suggestion {
    id: number;
    term_id: number;
    term: string;
    project: string;
    place: string;
    why: string;
    prompt: string;
}

export interface GrokStatus {
    /** Whether the webhook is set up, so words can be requested. */
    connected: boolean;
    last: { id: number; topic: string | null; count: number; added: number | null; state: 'waiting' | 'answered' | 'late' } | null;
}

export function describeRequest({ last }: GrokStatus): string {
    if (!last) return '';
    const about = last.topic ? ` about ${last.topic}` : '';
    if (last.state === 'waiting') return `Grok is finding ${last.count} words${about}. This can take a few minutes.`;
    if (last.state === 'late') return "Grok hasn't answered your last request. Check the bot's chat, then ask again.";
    if (!last.added) return 'Grok only found words you already have. Try another topic.';
    return `Grok sent ${last.added} new ${last.added === 1 ? 'word' : 'words'}${about}.`;
}

/** Split a prompt around the term it demonstrates: [before, match, after]. */
export function splitAtTerm(prompt: string, term: string): [string, string, string] {
    const escape = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    // The exact term, or its first word in another form ("Ducking" in "Duck the music").
    const stem = term.split(/[\s-]/)[0].replace(/(ing|ed|s|e)$/i, '');
    const patterns = [escape(term) + '\\w*', ...(stem.length > 3 ? ['\\b' + escape(stem) + '\\w*'] : [])];
    for (const pattern of patterns) {
        const found = new RegExp(pattern, 'i').exec(prompt);
        if (found) {
            const end = found.index + found[0].length;
            return [prompt.slice(0, found.index), found[0], prompt.slice(end)];
        }
    }
    return [prompt, '', ''];
}

export function fromNow(iso: string): string {
    const minutes = Math.max(1, Math.round((Date.parse(iso) - Date.now()) / 60000));
    const format = new Intl.RelativeTimeFormat('en', { numeric: 'auto' });
    if (minutes < 60) return format.format(minutes, 'minute');
    if (minutes < 60 * 24) return format.format(Math.round(minutes / 60), 'hour');
    return format.format(Math.round(minutes / 60 / 24), 'day');
}

export const days = (n: number) => `${n} ${n === 1 ? 'day' : 'days'}`;
