/** Fictional answers to review the interface in a browser, without the app (`npm run dev`).
 *
 *  Open `/#menu`, `/#lock` or `/#general`. The password is "demo".
 */
import type { Language, MenuBarIcon, Preview, State, Theme } from './types';

const icon = (color: string): string =>
  btoa(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect x="6" y="6" width="52" height="52" rx="13" fill="${color}"/></svg>`);

const applications = [
  { id: '1', name: 'Ledger', bundle: 'com.example.ledger', icon: icon('#7fd962') },
  { id: '2', name: 'Diary', bundle: 'com.example.diary', icon: icon('#73b8ff') },
  { id: '3', name: 'Letters', bundle: 'com.example.letters', icon: icon('#f26d78') },
];

const state: State = {
  language: 'english',
  theme: 'system',
  locking: true,
  launchAtLogin: false,
  menuBarIcon: 'lock',
  unlocked: false,
  applications: [],
  loginItem: 'off',
  loginError: null,
  version: '0.0.0',
};

const restored = { theme: 'dark', launchAtLogin: true, menuBarIcon: 'folder' } as const;

const commands: Record<string, (args: never) => unknown> = {
  unlock_menu: ({ password }: { password: string }) => {
    if (password !== 'demo') return 'wrong';
    Object.assign(state, { unlocked: true, applications });
    return 'right';
  },
  unlock_app: ({ password }: { password: string }) => (password === 'demo' ? 'right' : 'wrong'),
  add_applications: () => {
    const id = String(Date.now());
    state.applications = [...state.applications, { id, name: 'Sketches', bundle: 'com.example.sketches', icon: icon('#d2a6ff') }];
  },
  remove_application: ({ id }: { id: string }) => {
    state.applications = state.applications.filter((application) => application.id !== id);
  },
  set_locking: ({ on }: { on: boolean }) => void (state.locking = on),
  set_launch_at_login: ({ on }: { on: boolean }) => void (state.launchAtLogin = on),
  set_language: ({ language }: { language: Language }) => void (state.language = language),
  set_theme: ({ theme }: { theme: Theme }) => void (state.theme = theme),
  set_menu_bar_icon: (args: { icon: MenuBarIcon }) => void (state.menuBarIcon = args.icon),
  save_password: ({ password, confirmation }: { password: string; confirmation: string }) => {
    if (!password || password !== confirmation) throw 'Passwords do not match';
  },
  export_backup: () => 'Lockapp vlv backup.lockappvlv',
  choose_backup: () => 'Lockapp vlv backup.lockappvlv',
  open_backup: ({ password }: { password: string }): Preview => {
    if (password !== 'demo') throw 'Wrong password';
    const { language, theme, locking, launchAtLogin, menuBarIcon } = state;
    const before = { language, theme, locking, launchAtLogin, menuBarIcon };
    return {
      applications: applications.map((application, index) => ({ ...application, installed: index !== 1 })),
      removed: ['Sketches'],
      before,
      after: { ...before, ...restored },
      passwordChanges: true,
    };
  },
  restore_backup: () => void Object.assign(state, restored),
};

let notify: (state: State) => void = () => {};

export const demo = {
  async invoke(command: string, args: unknown = {}): Promise<unknown> {
    const answer = commands[command]?.(args as never);
    if (command === 'state') return structuredClone(state);
    notify(structuredClone(state));
    return answer;
  },
  listen(callback: (state: State) => void) {
    notify = callback;
  },
};
