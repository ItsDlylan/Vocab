import { invoke } from "@tauri-apps/api/core";
import type { Answered, Hint, Snapshot, Trial, Word, Wrong } from "../../resources/js/lib/study";

export interface Settings {
  /** Hours between reminders; 0 turns them off. */
  reminder_hours: number;
  due_in_menu_bar: boolean;
  launch_at_login: boolean;
  /** Empty until connected. */
  server: string;
  /** Look for a place to use a word in `project` every day. */
  daily: boolean;
  /** Path; empty until one is picked. */
  project: string;
  last_check: string;
}

export interface Logins {
  rules: { folder: string; claude: string }[];
  available: string[];
}

export interface Projects {
  all: { name: string; path: string; login: string | null }[];
  last: string;
}

/** Where a term helps in a project, and where it doesn't. */
export interface Advice {
  /** Null when nothing in the project suits the term. */
  good_fit: { where: string; why: string; prompt: string } | null;
  poor_fit: { where: string; why: string };
  /** Why it couldn't be kept in the library, if so. */
  unsaved: string | null;
}

/** Your own prompt against the vague one. */
export interface Round {
  tries: number;
  hits: number;
  vague_hits: number;
  reply: string;
  vague_reply: string;
}

const info = ({ id, term, definition, effect, prompt, weak_prompt }: Word) => ({ id, term, definition, effect, prompt, weak_prompt });

export const listProjects = () => invoke<Projects>("list_projects");
export const addProject = () => invoke<Projects>("add_project");
export const findUse = (project: string, word: Word) => invoke<Advice>("find_use", { project, term: info(word) });
/** Test a word on Claude. `unsaved` says why the result couldn't be kept, if so. */
export const testWord = (word: Word) => invoke<Trial & { unsaved: string | null }>("test_word", { term: info(word) });
export const steer = (word: Word, own: string) => invoke<Round & { unsaved: string | null }>("steer", { term: info(word), own });
export const cancelFind = () => invoke<void>("cancel_find");

export const listLogins = () => invoke<Logins>("list_logins");
export const addLogin = (claude: string) => invoke<Logins>("add_login", { claude });
export const removeLogin = (folder: string) => invoke<Logins>("remove_login", { folder });
export const checkNow = () => invoke<string>("check_now");

export const getSnapshot = (extra = false) => invoke<Snapshot>("snapshot", { extra });
/** An empty answer means "show me". `hints` counts the hints shown. */
export const answer = (id: number, answer: string, hints: number) => invoke<Answered | Hint | Wrong>("answer", { id, answer, hints });
/** Start a new word once its lesson is done. */
export const learn = (id: number) => invoke<void>("learn", { id });
export const practice = (id: number, body: string) => invoke<void>("practice", { id, body });
export const claudeConnected = () => invoke<boolean>("claude_connected");
export const setClaudeConnected = (on: boolean) => invoke<void>("set_claude_connected", { on });
export const markUsed = (id: number, prompt?: string) => invoke<Snapshot>("mark_used", { id, prompt: prompt ?? null });
export const ask = (topic: string, count: number) => invoke<Snapshot>("ask_grok", { topic, count });
export const connect = (server: string, key: string) => invoke<Snapshot>("connect", { server, key });
export const disconnect = () => invoke<void>("disconnect");
export const getSettings = () => invoke<Settings>("get_settings");
export const saveSettings = (settings: Settings) => invoke<void>("save_settings", { settings });
export const openWeb = () => invoke<void>("open_web");
export const hidePanel = () => invoke<void>("hide_panel");
export const quit = () => invoke<void>("quit");
