/** State of a window. Rust owns it: actions ask for a change and the new state comes back. */
import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { asPane, asView, palette, translate, type Pane, type TextKey } from './logic';
import type { Answer, Language, LinkName, MenuBarIcon, Preview, State, Theme } from './types';

export const view = asView(location.hash);

export const app = $state<{ state: State | null; pane: Pane; error: string; stillOpen: boolean; round: number }>({
  state: null,
  pane: asPane(location.hash.slice(1)),
  error: '',
  /** The protected app did not quit when it was asked to. */
  stillOpen: false,
  /** Grows when the lock screen starts again for another app. */
  round: 0,
});

export const t = (key: TextKey): string => translate(app.state?.language ?? 'english', key);

const run = async (command: string, args?: Record<string, unknown>): Promise<unknown> =>
  isTauri() ? invoke(command, args) : (await import('./demo')).demo.invoke(command, args);

async function call(command: string, args?: Record<string, unknown>): Promise<unknown> {
  try {
    const result = await run(command, args);
    app.error = '';
    return result;
  } catch (error) {
    app.error = String(error);
  }
}

const refresh = async () => {
  const state = (await call('state')) as State | undefined;
  if (state) app.state = state;
};

export const actions = {
  unlock: (password: string) =>
    run(view === 'lock' ? 'unlock_app' : 'unlock_menu', { password }).catch(() => 'denied') as Promise<Answer>,
  closeMenu: () => call('close_menu'),
  add: () => call('add_applications'),
  remove: (id: string) => call('remove_application', { id }),
  preferences: (pane: 'general' | 'about') => call('open_preferences', { pane }),
  locking: (on: boolean) => call('set_locking', { on }),
  launchAtLogin: (on: boolean) => call('set_launch_at_login', { on }),
  language: (language: Language) => call('set_language', { language }),
  theme: (theme: Theme) => call('set_theme', { theme }),
  menuBarIcon: (icon: MenuBarIcon) => call('set_menu_bar_icon', { icon }),
  /** These two answer with the reason of the failure, or nothing. */
  savePassword: (password: string, confirmation: string) => reason(run('save_password', { password, confirmation })),
  resetPassword: () => reason(run('reset_password')),
  /** These answer with a value, which is empty if the user cancels, or with the problem. */
  exportBackup: () => answer<string>(run('export_backup')),
  chooseBackup: () => answer<string>(run('choose_backup')),
  openBackup: (password: string) => answer<Preview>(run('open_backup', { password })),
  cancelBackup: () => call('cancel_backup'),
  restoreBackup: () => reason(run('restore_backup')),
  open: (link: LinkName) => call('open_link', { link }),
  quit: () => call('quit'),
};

const reason = (result: Promise<unknown>): Promise<string> =>
  result.then(
    () => '',
    (error) => String(error),
  );

const answer = <T>(result: Promise<unknown>): Promise<{ value: T | null; problem: string }> =>
  result.then(
    (value) => ({ value: value as T | null, problem: '' }),
    (error) => ({ value: null, problem: String(error) }),
  );

/** Connects the window. */
export async function start() {
  const light = matchMedia('(prefers-color-scheme: light)');
  const paint = () => (document.documentElement.dataset.theme = palette(app.state?.theme ?? 'system', light.matches));
  $effect.root(() => {
    $effect(() => {
      paint();
      document.documentElement.lang = app.state?.language === 'spanishMexico' ? 'es-MX' : 'en';
    });
  });
  light.addEventListener('change', paint);
  // The login item can change in System Settings.
  if (view === 'preferences') addEventListener('focus', () => void refresh());

  if (isTauri()) {
    await listen<State>('state', (event) => (app.state = event.payload));
    await listen<string>('pane', (event) => (app.pane = asPane(event.payload)));
    await listen('still-open', () => (app.stillOpen = true));
    await listen('lock-reset', () => {
      app.stillOpen = false;
      app.round += 1;
    });
  } else {
    (await import('./demo')).demo.listen((state) => (app.state = state));
  }
  await refresh();
}
