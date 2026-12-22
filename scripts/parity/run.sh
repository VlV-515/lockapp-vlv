#!/usr/bin/env bash
# Compares the Rust logic with the original Swift code, using the same data.
# It works on throwaway preference domains and never reads the Keychain.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."
[[ -f "$HOME/.cargo/env" ]] && source "$HOME/.cargo/env"
OUT="$(mktemp -d)"
DOMAIN="lockapp-parity-$$"
SWIFT="legacy/swift/Sources/LockAppVLv"
trap 'defaults delete "$DOMAIN" >/dev/null 2>&1 || true; defaults delete "$DOMAIN-apps" >/dev/null 2>&1 || true; rm -rf "$OUT"' EXIT

python3 scripts/parity/cases.py "$OUT/cases.json"
swiftc -swift-version 5 -o "$OUT/swift" scripts/parity/main.swift \
  "$SWIFT"/{App/AppBranding,App/AppLocalization,Core/LockedApplication,Services/AppSettings,UI/AppState}.swift
rust() { PARITY_DOMAIN="$DOMAIN" PARITY_CASES="$OUT/cases.json" cargo test -q -p lockapp-vlv "parity::$1" -- --ignored --nocapture; }

"$OUT/swift" match "$OUT/cases.json" > "$OUT/match.swift"
rust matching > "$OUT/match.rust"
find /System/Applications -maxdepth 2 -name '*.app' -print0 | sort -z > "$OUT/apps"
xargs -0 "$OUT/swift" describe "$DOMAIN-apps" < "$OUT/apps" > "$OUT/describe.swift"
PARITY_APPS="$OUT/apps" rust describe > "$OUT/describe.rust"
"$OUT/swift" write "$DOMAIN" "$OUT/cases.json" > "$OUT/swift-to-rust.swift"
rust read > "$OUT/swift-to-rust.rust"
rust write > "$OUT/rust-to-swift.rust"
"$OUT/swift" read "$DOMAIN" > "$OUT/rust-to-swift.swift"
"$OUT/swift" texts > "$OUT/texts.swift"
python3 scripts/parity/compare.py "$OUT"
