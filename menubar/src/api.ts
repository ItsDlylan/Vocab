import { invoke } from "@tauri-apps/api/core";
import type { Snapshot } from "../../resources/js/lib/study";

export interface Settings {
  /** Hours between reminders; 0 turns them off. */
  reminder_hours: number;
  word_in_menu_bar: boolean;
  launch_at_login: boolean;
  /** Empty until connected. */
  server: string;
}

export const getSnapshot = (extra = false) => invoke<Snapshot>("snapshot", { extra });
export const review = (id: number, knew: boolean) => invoke<Snapshot>("review", { id, knew });
export const markUsed = (id: number) => invoke<Snapshot>("mark_used", { id });
export const ask = (topic: string, count: number) => invoke<Snapshot>("ask_grok", { topic, count });
export const connect = (server: string, key: string) => invoke<Snapshot>("connect", { server, key });
export const disconnect = () => invoke<void>("disconnect");
export const getSettings = () => invoke<Settings>("get_settings");
export const saveSettings = (settings: Settings) => invoke<void>("save_settings", { settings });
export const openWeb = () => invoke<void>("open_web");
export const hidePanel = () => invoke<void>("hide_panel");
export const quit = () => invoke<void>("quit");
