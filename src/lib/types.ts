/** Mirrors `State` in `src-tauri/src/commands.rs`. */
export type Language = 'english' | 'spanishMexico';
export type Theme = 'dark' | 'light' | 'system';
export type MenuBarIcon = 'lock' | 'document' | 'folder' | 'calendar' | 'grid' | 'gear';
export type LinkName = 'profile' | 'project' | 'license';
/** Result of typing a password. `denied`: macOS did not let the app read the stored one. */
export type Answer = 'right' | 'wrong' | 'denied';

export interface Application {
  id: string;
  name: string;
  bundle: string | null;
  /** PNG in base 64. */
  icon: string | null;
}

/** What importing a backup would do. Mirrors `Preview` in `src-tauri/src/commands.rs`. */
export interface Preview {
  applications: (Application & { installed: boolean })[];
  removed: string[];
  before: Values;
  after: Values;
  passwordChanges: boolean;
}

export type Values = Pick<State, 'language' | 'theme' | 'locking' | 'launchAtLogin' | 'menuBarIcon'>;

export interface State {
  language: Language;
  theme: Theme;
  locking: boolean;
  launchAtLogin: boolean;
  menuBarIcon: MenuBarIcon;
  unlocked: boolean;
  /** Empty while the menu is locked. */
  applications: Application[];
  loginItem: 'off' | 'on' | 'approval';
  loginError: string | null;
  version: string;
}
