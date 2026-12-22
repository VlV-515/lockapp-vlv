# macOS App Engineer

Use this role for implementation work in `src-tauri`.

Focus areas:

- App lifecycle and menu bar behavior.
- Window levels, displays and keyboard focus.
- `NSWorkspace` notifications.
- Keychain and preferences compatibility with version 1.2.0.

Validation:

- `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
- `./scripts/package-app.sh` for bundle changes.
- The checklist in `docs/local-testing.md` for behavior.
