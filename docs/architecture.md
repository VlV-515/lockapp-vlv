# Architecture

Lockapp vlv is a menu bar app (`LSUIElement`) in Rust, with its windows in Tauri 2 and Svelte 5.

## Why Tauri

The interface is three small screens whose design matters, and CSS gives full control over them. The parts that must be fast or cannot fail are native: the watcher, the menu bar icon, the covers and the Keychain. The cost is a larger app and more memory while a window is open. [Benchmarks](benchmarks.md) has the numbers.

## Components

`crates/core`, rules with `#![forbid(unsafe_code)]`:

- `application.rs`: the protected list, its stored format and how a running app is matched.
- `guard.rs`: which app is covered and which ones are unlocked.
- `backup.rs`: the encrypted file of the backups.
- `password.rs`, `settings.rs`, `localization.rs`: validation, defaults and texts.

`src-tauri`, macOS integration:

- `lib.rs`: start, and what follows each decision of the guard.
- `monitor.rs`: notifications of apps that come to the front or quit, and of displays that change.
- `lock_screen.rs`: covers, form and shortcut.
- `menu_panel.rs`, `preferences.rs`, `tray.rs`: panel, settings window and menu bar icon.
- `keychain.rs`, `store.rs`, `model.rs`: password, preferences and shared state.
- `commands.rs`: what the interface can ask for. It checks access here, not in the page.
- `backup.rs`: writes backups in Downloads and lets the user choose one.
- `applications.rs`, `login_item.rs`, `links.rs`, `appearance.rs`, `main_loop.rs`: helpers.

`src`: `lib/app.svelte.ts` holds the state sent by Rust, `lib/logic.ts` the rules without a screen, and `lib/demo.ts` fictional answers for the browser.

## Locking

1. `NSWorkspace` reports the app that comes to the front.
2. The core decides whether it is protected and still locked.
3. A native cover appears on every display. It takes the keyboard without letting anything typed reach another app: Lockapp vlv is active while it covers, and unlocking brings the protected app back.
4. The password form loads over the main display. If it fails, the covers stay and the shortcut still works.
5. The right password removes everything. The app stays unlocked until it quits.

With `Shift + Option + Command + Esc` the app is asked to quit, and the displays stay covered until it does. The lock screen shows only the password field, so it does not mention the shortcut.

The app does not inject into, modify, or sandbox other apps. It is a visual gate.

## Password

The Keychain item is the one of the Swift versions: the bundle identifier as service and `master` as account. Only a missing item creates the default password. If macOS denies access, nothing is unlocked and the screen says so.

macOS ties that access to the signature of the app. Ad-hoc signatures change with every version, so macOS can ask again after an update.

## Backups

**Settings > Backup** saves `Lockapp vlv backup.lockappvlv` in Downloads, without replacing earlier ones: a header with the format version, a salt, a nonce and the settings as JSON, encrypted with XChaCha20-Poly1305. The key comes from the master password through Argon2id (64 MiB, 3 passes).

The password is not in the file. To import, the user types the one they had when exporting; if it opens the backup, a review shows what would change: the apps and whether they are installed, the ones that would lose protection, the settings and the password. Nothing changes until the user accepts, and then that password becomes the master password again. It is stored before the settings change, so if the Keychain refuses, nothing is replaced. Importing replaces the whole list, it does not merge. Apps that moved get their location on this Mac; the ones that are not installed stay on the list. Without the password the backup cannot be recovered.

## Memory

The web views are created when a window opens and destroyed when it closes. In the background there is only the native part.
