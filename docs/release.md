# Release Workflow

GitHub Releases is the primary channel and SourceForge is the mirror.

## Version

The version lives in `package.json`, and `Cargo.toml` must match; packaging stops if they differ. The current version is `2.2.0`.

## Build the assets

From the committed release state:

```bash
npm run check && npm test
cargo test --workspace
./scripts/package-release.sh
```

The file name carries the architecture of the Mac that builds it:

```text
dist/Lockapp-vlv-2.2.0-macos-arm64-unsigned.zip
dist/Lockapp-vlv-2.2.0-macos-arm64-unsigned.zip.sha256
```

Verify them from `dist`, so the checksum file stays portable:

```bash
cd dist
shasum -a 256 -c Lockapp-vlv-2.2.0-macos-arm64-unsigned.zip.sha256
codesign --verify --deep --strict --verbose=2 "Lockapp vlv.app"
```

## Publish

Use the exact commit that produced the ZIP:

```bash
git tag v2.2.0
git push origin main v2.2.0
gh release create v2.2.0 \
  dist/Lockapp-vlv-2.2.0-macos-arm64-unsigned.zip \
  dist/Lockapp-vlv-2.2.0-macos-arm64-unsigned.zip.sha256 \
  --title "Lockapp vlv 2.2.0" \
  --notes-file .github/release-notes/v2.2.0.md
```

Then download the ZIP again and compare its checksum.

## Signing

Releases are ad-hoc signed only. They are not signed with an Apple Developer ID certificate and they are not notarized. The README and the release notes must say so, and must say that macOS can ask for access to the Keychain after an update.
