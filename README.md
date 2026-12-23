<div align="center">

<img src="Support/AppIcon.png" width="148" alt="Lockapp vlv icon: four apps in a grid, the amber one with a keyhole">

# Lockapp vlv

**Put a password in front of the apps you choose.**

A quiet menu bar app for macOS.<br>
Free, open source, and local.

[**Download v2.2.0**](https://github.com/VlV-515/lockapp-vlv/releases/tag/v2.2.0) · [Install](#install) · [First run](#first-run) · [What's new](.github/release-notes/v2.2.0.md) · [SourceForge](https://sourceforge.net/projects/lockapp-vlv/)

<img alt="Version 2.2.0" src="https://img.shields.io/badge/version-2.2.0-E6B450?style=flat-square&labelColor=0B0E14">
<img alt="macOS 13 or newer" src="https://img.shields.io/badge/macOS-13%2B-73B8FF?style=flat-square&logo=apple&logoColor=white&labelColor=0B0E14">
<img alt="Built with Rust and Tauri 2" src="https://img.shields.io/badge/Rust-Tauri%202-F26D78?style=flat-square&logo=rust&logoColor=white&labelColor=0B0E14">
<img alt="MIT license" src="https://img.shields.io/badge/license-MIT-7FD962?style=flat-square&labelColor=0B0E14">

<img src="docs/assets/readme/demo.png" width="860" alt="A protected app opens, the lock screen covers it, and the right password shows it again">

</div>

## Features

- **Covers every display** as soon as a protected app comes to the front.
- **Discreet.** The lock screen never says which app is behind it, and the menu asks for the password before showing your list.
- **A way out.** `⇧⌥⌘Esc` closes the protected app without unlocking it.
- **Blends in.** Six menu bar icons: lock, document, folder, calendar, grid, or gear.
- **Dark, light, or system theme**, with the Ayu palette.
- **English and Spanish (Mexico).**
- **Starts at login**, if you want.
- **Backups.** One encrypted file takes your settings, list and password to another Mac.
- **Private.** No account, ads, analytics, or cloud. The password stays in your Keychain.

<p align="center">
  <img src="docs/assets/readme/menu-dark.png" width="32%" alt="Menu with three protected apps, dark theme">
  <img src="docs/assets/readme/menu-light.png" width="32%" alt="The same menu in the light theme">
</p>
<p align="center">
  <img src="docs/assets/readme/settings-dark.png" width="49%" alt="General settings, dark theme">
  <img src="docs/assets/readme/settings-light.png" width="49%" alt="General settings, light theme">
</p>
<p align="center">
  <img src="docs/assets/readme/backup-review-dark.png" width="49%" alt="Review before importing a backup: which apps are installed and which ones lose protection, dark theme">
  <img src="docs/assets/readme/backup-light.png" width="49%" alt="Backup settings, to export and import, light theme">
</p>

## Install

1. Download the ZIP and its `.sha256` file from the [2.2.0 release](https://github.com/VlV-515/lockapp-vlv/releases/tag/v2.2.0). [SourceForge](https://sourceforge.net/projects/lockapp-vlv/files/) has the same files.
2. Optional but recommended: verify the download.

   ```bash
   shasum -a 256 -c Lockapp-vlv-2.2.0-macos-arm64-unsigned.zip.sha256
   ```

3. Unzip it and move `Lockapp vlv.app` to `/Applications`.
4. Open it. If macOS blocks it, go to **System Settings > Privacy & Security** and choose **Open Anyway**.

The download is for Macs with Apple silicon. On an Intel Mac, build from source.

> **Signing status:** releases are ad-hoc signed. They are not signed with an Apple Developer ID or notarized by Apple, so macOS warns on the first launch. After an update it can also ask for your Mac password, to let the new version read the password stored in your Keychain: choose **Always Allow**.

## First run

1. Click the menu bar icon and enter the initial password, `vlv`.
2. In **Settings > Security**, save your own password.
3. In the menu, click **+** and choose the apps to protect.

An app stays unlocked until it quits.

## Performance

The web view exists only while a window is open; in the background there is only native code. [See the comparison with the Swift version](docs/benchmarks.md), including what got heavier.

## What it does not do

Lockapp vlv is a visual gate for your own Mac, not a security boundary. It does not encrypt data, sandbox apps, or stop someone who can use the Terminal. There is no Touch ID, no parental control, and no sync.

## Development

```bash
npm ci
npm run check && npm test
cargo test --workspace
./scripts/package-app.sh
```

Needs macOS 13, Rust 1.88 and Node.js 22 or newer, and the Xcode Command Line Tools. The app is left in `dist/`.

| Folder | Contents |
| --- | --- |
| `crates/core` | Matching, locking, settings, and text rules, without `unsafe` |
| `src-tauri` | macOS integration: covers, menu bar, Keychain |
| `src` | Menu, lock screen, and settings, in Svelte |
| `Support` | Icon sources |
| `docs` | [Architecture](docs/architecture.md), [commands](docs/commands.md), [local testing](docs/local-testing.md), [releases](docs/release.md) |
| `legacy/swift` | The last Swift version, 1.2.0 |

## License

[MIT](LICENSE). Use it, study it, fork it, and make it yours.
