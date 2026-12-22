# Command Reference

Requires Node.js 22 and Rust 1.88 or newer, from rustup, and the Xcode Command Line Tools.

## Develop

```bash
npm ci
npm run dev
```

Opens the interface in a browser with fictional data. To run the real app, see [local testing](local-testing.md).

## Validate

```bash
npm run check && npm test
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
./scripts/parity/run.sh
```

The last one compiles the original Swift code and compares both versions with the same data: 39,168 app matches, the apps of macOS, the preferences in both directions and the texts. It uses throwaway preferences and never reads the Keychain.

## Texts

They live in `crates/core/src/localization.rs`. After changing them:

```bash
cargo run -p lockapp-core --example texts > src/lib/texts.json
```

## Icons

```bash
python3 scripts/generate-app-icon.py
```

Renders `Support/AppIcon.svg` and `Support/TrayIcon.svg`.

## Package

```bash
./scripts/package-app.sh
```

Leaves `dist/Lockapp vlv.app` with an ad-hoc signature. It stops if the versions differ or if the binary contains the home folder of the builder.

```bash
./scripts/package-release.sh
```

Also creates the ZIP and its checksum. [Release workflow](release.md) and [SourceForge](sourceforge.md) continue from there.

## Swift version

```bash
./legacy/swift/scripts/package-app.sh
```

Leaves version 1.2.0 in `legacy/swift/dist/`.
