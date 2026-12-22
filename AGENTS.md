# Lockapp vlv Agent Guide

- Always use the local `caveman` skill in `ultra` mode for this project.

Lockapp vlv is a public macOS menu bar app that covers chosen apps with a password screen. It is written in Rust with Tauri 2 and Svelte 5.

## Start Here

- Read `.codex/project-brief.md` before planning product or architecture work.
- Read `.codex/rules/*.md` before editing source code.
- Use `.codex/skills/lockapp-vlv-development/SKILL.md` for implementation tasks.
- Use `.codex/agents/*.md` when spawning or role-playing specialized agents.

## Stack

- `crates/core` (`lockapp-core`): rules without `unsafe` and without macOS.
- `src-tauri` (`lockapp-vlv`): AppKit, Keychain and ServiceManagement through `objc2`, and the Tauri windows.
- `src`: the interface in Svelte. The web view exists only while a window is open.
- `legacy/swift`: version 1.2.0 in Swift. It has to keep compiling; do not add features to it.

## Commands

- `npm run dev`: review the interface in a browser, with fictional data.
- `npm run check && npm test`: check and test the interface.
- `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings`.
- `./scripts/parity/run.sh`: compare the rules with the Swift version.
- `./scripts/package-app.sh`: create `dist/Lockapp vlv.app` with a release build and ad-hoc signing.

Full command reference: `docs/commands.md`

## Git

This repo uses focused local commits. Do not push unless explicitly asked.

## Important Constraints

- Test with the separate identity of `docs/local-testing.md`. The normal build uses the real password and preferences of the user.
- Keep the bundle identifier, the preference keys and formats, and the Keychain item.
- Only a missing Keychain item may create the default password. Any other error must not unlock anything.
- Keep the version equal in `package.json` and `Cargo.toml`.
- Keep user-facing app copy in English by default, with Spanish (Mexico) as an option. Texts live in `crates/core/src/localization.rs`.
- Colors come from the Ayu tokens in `src/app.css`, shared with Nexus vlv.
- Do not add Touch ID, Bluetooth ID, Network ID, subscriptions, private gallery, or private notes unless explicitly requested later.
- Do not version generated build outputs: `.build/`, `build/`, `target/`, and `dist/` stay ignored.
- Do not open the app in automation unless the user asks for it.

## Documentation

- `docs/architecture.md`: implementation overview.
- `docs/local-testing.md`: how to test without touching real data.
- `docs/benchmarks.md`: comparison with the Swift version.
- `docs/release.md` and `docs/sourceforge.md`: publishing.
