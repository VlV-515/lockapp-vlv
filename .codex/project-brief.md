# Lockapp vlv Project Brief

A public macOS menu bar app that puts chosen apps behind a password screen.

## Goals

- Let users choose installed macOS applications to protect.
- Require the master password before showing the protected app list.
- Cover every display when a protected app becomes active, until the master password is typed or the app quits.
- Never show the name of the protected app on the lock screen.
- Allow closing the protected app with `Shift + Option + Command + Esc`.
- Support launch at login as a configurable setting.
- Dark, light and system themes with the Ayu palette of Nexus vlv.
- English by default, Spanish (Mexico) from Settings.
- Store the master password in Keychain.

## Non-Goals

- No Touch ID, Bluetooth ID, or Network ID.
- No subscription or upgrade system.
- No private gallery or private notes.
- No enterprise device management claims.
- No App Store publication workflow unless requested later.

## Current Implementation

- Rust workspace: `crates/core` with the rules and `src-tauri` with the macOS side.
- Svelte 5 interface in `src`, in web views that exist only while a window is open.
- `scripts/package-app.sh` creates `dist/Lockapp vlv.app`.
- Version 1.2.0, in Swift, is kept in `legacy/swift`.
