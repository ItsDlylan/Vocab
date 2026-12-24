// Shared by the web app and the menu bar app (menubar/src).

/** The question. The word stays on the server until it is answered, unless it is new. */
export interface Card {
    id: number;
    topic: string | null;
    is_new: boolean;
    cue: { kind: 'situation' | 'vague' | 'held' | 'meaning'; text: string };
    /** A new word, to be taught before it is tested. Missing from servers before lessons were added. */
    lesson?: Word | null;
    hints?: { meaning: string | null; letter: string; words: number };
}

/** A word with everything about it. */
export interface Word {
    id: number;
    term: string;
    topic: string | null;
    category: string | null;
    definition: string;
    /** What the word gets a model to do that the vague prompt doesn't. */
    effect: string | null;
    /** An SVG drawing of what the word means, for words you can see. */
    picture: string | null;
    picture_note: string | null;
    /** The address of a generated image, shown instead of the drawing. */
    image: string | null;
    /** A problem the word solves. */
    situation: string | null;
    weak_prompt: string | null;
    prompt: string;
    source_title: string | null;
    source_url: string | null;
    /** Longest gap it was recalled after, since the last miss. */
    held_days: number;
    trial: Trial | null;
}

/** A different word that also fits. It gets a hint and a second try. */
export interface Hint {
    result: 'alternative';
    hint: string;
    words: number;
}

/** A wrong try, with another hint to come. */
export interface Wrong {
    result: 'wrong';
}

export interface Answered {
    result: 'correct' | 'hinted' | 'miss';
    /** Whether this was the first time the word came up. */
    first: boolean;
    earned: number;
    term: Word;
    next_due: string;
    /** The studied word that was typed instead. */
    mixed_up: { term: string; definition: string } | null;
    /** Whether to offer writing a prompt before showing the example. */
    write: boolean;
}

/** A vague request alone, with the word added, and with a plain description added. All runs summed. */
export interface Trial {
    model: string;
    tries: number;
    /** How many replies did what the word means. */
    vague_hits: number;
    word_hits: number;
    plain_hits: number;
    vague_reply: string;
    word_reply: string;
    plain_reply: string;
}

export function describeTrial({ vague_hits, word_hits, plain_hits, tries }: Trial): string {
    if (vague_hits === tries) return 'Claude did this without the word too.';
    // A gap smaller than two thirds of the tries could easily be chance.
    const helped = (hits: number) => (hits - vague_hits) * 3 >= tries * 2;
    if (helped(word_hits) && helped(plain_hits)) return 'The word helped, and so did describing it in full.';
    if (helped(word_hits)) return 'The word helped more than the vague request alone.';
    if (helped(plain_hits)) return 'Describing it in full worked better than the word.';
    return 'Too close to call.';
}

/** How many hints will have been shown after the next one, or null when none are left. */
export function nextHint({ hints }: Card, shown: number): number | null {
    if (!hints || shown >= 2) return null;
    return shown === 0 && hints.meaning ? 1 : 2;
}

const countWords = (words: number) => (words === 1 ? 'one word' : `${words} words`);

export function hintLines({ hints }: Card, shown: number): string[] {
    if (!hints) return [];
    return [
        ...(shown >= 1 && hints.meaning ? [`Meaning: ${hints.meaning}`] : []),
        ...(shown >= 2 ? [`It is ${countWords(hints.words)}, starting with ${hints.letter}.`] : []),
    ];
}

/** Whether the word was typed from memory. Capitals, spaces and punctuation don't matter. */
export function typedWord(said: string, term: string): boolean {
    const plain = (text: string) => text.toLowerCase().replace(/[^\p{L}\p{N}]/gu, '');
    return plain(said).includes(plain(term));
}

export const cueTitle = ({ cue, is_new }: Card): string => {
    if (cue.kind === 'meaning') return is_new ? 'New word. Any guess what this is called?' : 'What is this called?';
    if (cue.kind === 'vague') return 'Someone wrote this prompt. Which word would sharpen it?';
    return is_new ? 'New word. Any guess what you would ask for?' : 'What would you ask for?';
};

export function verdict({ result, first, term, next_due }: Answered): string {
    if (result === 'correct') return first ? "Right, and you hadn't studied it yet." : 'Right.';
    if (result === 'hinted') return `Right, with a hint. You'll see it again ${fromNow(next_due)}.`;
    return first ? `This one is called ${term.term}. It comes back ${fromNow(next_due)}.` : `Not this time. It comes back ${fromNow(next_due)}.`;
}

export const hintText = ({ hint, words }: Hint): string => `That fits too. Vocab is after another one: ${countWords(words)}, starting with ${hint}.`;

export interface Snapshot {
    /** While this is set, `recent`, `suggestion` and `round` stay empty, because they name words. */
    card: Card | null;
    due: number;
    /** Words recalled unaided after 14 days or more, and not missed since. */
    learned: number;
    started: number;
    total: number;
    inbox: number;
    /** Days in the last 30 with a word used in real work. */
    used_days: number;
    next_due: string | null;
    /** New words are waiting because there are enough reviews. */
    paused: boolean;
    /** New words not yet recalled on a later day, and how many of those there can be before others wait. */
    learning?: number;
    learning_limit?: number;
    points: number;
    recent: Word[];
    grok: GrokStatus;
    /** Today's find from the menu bar app's daily check, until it is used. */
    suggestion: Suggestion | null;
    /** Today's word to steer Claude with, in the menu bar app. */
    round: Word | null;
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

/** Why no new word is offered, if some are left. */
export function whyWaiting({ started, total, paused, learning = 0, learning_limit = Infinity }: Snapshot): string {
    if (started >= total) return '';
    if (paused) return 'New words are waiting until you have fewer reviews.';
    if (learning < learning_limit) return '';
    return `You are learning ${learning} words. Recall one on another day and the next new word joins.`;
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

/** Drawings can come from a bot, so they are only shown as images, where scripts can't run. */
export const drawingUrl = (svg: string) => `data:image/svg+xml,${encodeURIComponent(svg)}`;

/** What to show for a word: its image, else its drawing. */
export function pictureUrl({ image, picture }: Pick<Word, 'image' | 'picture'>): string | null {
    return image ?? (picture && drawingUrl(picture));
}
