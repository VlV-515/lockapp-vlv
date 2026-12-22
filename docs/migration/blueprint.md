# Blueprint: from Swift to Rust

Made with the `migrate-to-rust` skill, stage 1.

## 1. Audit

14 Swift files and no tests. Defects found by reading the code:

| Defect | Origin | In 2.0.0 |
| :-- | :-- | :-- |
| Any Keychain error counts as "no password", so the default one is accepted and can replace the real one | `KeychainPasswordStore.swift` | Only a missing item creates the default password |
| A new password is saved by deleting the old one first | `KeychainPasswordStore.swift` | Replaced in one step |
| A display connected while locked stays uncovered | `LockOverlayController.swift` | Covered again when displays change |
| Closing a protected app locks the ones already unlocked | `AppDelegate.swift` | Each app is tracked on its own |
| The cover leaves before the app quits, so a save dialog shows its window | `AppDelegate.swift` | Covered until it really quits |
| The lock screen stays if the app quits by itself | `AppDelegate.swift` | Removed |
| An unrelated app with the same name is locked | `LockedApplication.swift` | The name counts only without a bundle identifier |
| Unlocked process numbers are never forgotten, and macOS reuses them | `AppDelegate.swift` | Forgotten when the app quits |
| There is no Edit menu, so `⌘V` does nothing in password fields | `AppDelegate.swift` | Added |
| The login item is registered on every start and its errors are hidden | `AppSettings.swift` | Changed only when needed, errors shown |
| Status messages stay when changing screens | `AppState.swift` | Each screen has its own |
| The front app is read every second | `ApplicationMonitor.swift` | Notifications only |
| Three wrong or missing texts in Spanish | `AppLocalization.swift` | Corrected |
| The SourceForge script looks for a file name that is never created | `publish-sourceforge.sh` | Rewritten |

## 2. Architecture

- `crates/core`: rules, with `#![forbid(unsafe_code)]`.
- `src-tauri`: AppKit, Keychain and ServiceManagement.
- `src`: interface in Svelte with the Ayu palette.

| Swift | Now |
| :-- | :-- |
| `LockedApplication.swift` | `core/src/application.rs` |
| `AppDelegate.swift` | `core/src/guard.rs`, `src-tauri/src/{lib,menu_panel,preferences,tray}.rs` |
| `AppSettings.swift`, `AppState.swift` | `core/src/settings.rs`, `src-tauri/src/{store,model,commands,login_item}.rs` |
| `KeychainPasswordStore.swift` | `core/src/password.rs`, `src-tauri/src/keychain.rs` |
| `ApplicationMonitor.swift` | `src-tauri/src/monitor.rs` |
| `LockOverlayController.swift` | `src-tauri/src/lock_screen.rs` |
| `AppLocalization.swift` | `core/src/localization.rs` |
| `MenuPanelView`, `PreferencesView`, `LockOverlayView` | `src/components` |

## 3. Interface of the core

Before, the lock state was a set and a flag inside the app delegate. Now `Guard` receives events and answers with a step (`Show`, `Focus`, `Hide`, `Stay`), so it is tested without windows.

## 4. Tests and parity

Unit, doc and property tests. `scripts/parity/run.sh` compiles the original Swift code and compares both versions: 39,168 app matches, 65 apps of macOS, preferences in both directions and 78 texts. The only differences are the fixed defects.

It found one regression during the migration: Foundation treats `Straße` and `STRASSE`, or an accent written as its own character, as equal. The first Rust version did not.

## 5. Exceptions to the skill

- **`unsafe`**: AppKit is an Objective-C API, so `forbid(unsafe_code)` applies only to the core.
- **`soa_simd` and `pgo_lto`**: there is no hot loop. The app waits for events.

## 6. Order

Core, macOS layer, parity, interface, packaging. The Swift code stays in `legacy/swift`.
