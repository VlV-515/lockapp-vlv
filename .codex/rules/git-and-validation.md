# Git and Validation

- Commit in focused milestones.
- The pre-commit hook runs `npm run check`, `npm test`, `cargo test --workspace` and `git diff --check`.
- Also run `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` for Rust changes.
- Run `./scripts/parity/run.sh` when the rules, preferences or texts change.
- Run `./scripts/package-app.sh` when changes affect packaging or launch.
- Do not push unless explicitly requested.
- Do not commit `.build/`, `build/`, `target/`, `dist/`, or `node_modules/`.
