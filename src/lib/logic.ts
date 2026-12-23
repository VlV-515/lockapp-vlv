/** Rules that need no screen. */
import texts from './texts.json';
import type { Answer, Language, Theme } from './types';

export type TextKey = keyof (typeof texts)['english'];

/** Texts come from `crates/core/src/localization.rs`; a Rust test keeps the file in sync. */
export const translate = (language: Language, key: TextKey): string => texts[language][key];

/** The palette to paint: `system` follows macOS. */
export const palette = (theme: Theme, systemIsLight: boolean): 'dark' | 'light' =>
  theme === 'system' ? (systemIsLight ? 'light' : 'dark') : theme;

export const PANES = ['general', 'security', 'backup', 'about'] as const;
export type Pane = (typeof PANES)[number];
export type View = 'menu' | 'lock' | 'preferences';

export const asPane = (name: string): Pane => PANES.find((pane) => pane === name) ?? 'general';

/** Each window loads the same page with another hash. */
export const asView = (hash: string): View => (hash === '#menu' ? 'menu' : hash === '#lock' ? 'lock' : 'preferences');

/** What to say after typing a password. */
export const complaint = (answer: Answer): TextKey | null =>
  ({ right: null, wrong: 'wrongPassword', denied: 'keychainDenied' } as const)[answer];

/** The tab that an arrow key leads to, or `null` for other keys. */
export function nextTab<T>(tabs: readonly T[], current: T, key: string): T | null {
  const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[key];
  if (!step) return null;
  return tabs[(tabs.indexOf(current) + step + tabs.length) % tabs.length];
}
