# Local Testing

The normal build uses your real password and preferences. Test with another identity, which has its own:

```bash
npm run tauri build -- --bundles app --config src-tauri/tauri.test.conf.json
open "target/release/bundle/macos/Lockapp vlv.app"
```

The password of that copy is `vlv`. After each new build macOS asks for access to its Keychain item, because the signature changed. To start clean:

```bash
defaults delete dev.vlv.lockappvlv.test
security delete-generic-password -s dev.vlv.lockappvlv.test
```

Quit the installed copy first, or both will cover the screen.

## Checklist

- Menu: wrong and right password, add an app, remove it, click outside to close.
- Lock screen: wrong and right password, paste, and the shortcut to close the app.
- An app that asks to save before closing stays covered.
- An app that quits by itself removes the lock screen.
- Two protected apps: closing one leaves the other unlocked.
- Connect a display while the lock screen is open.
- Backup: export, change everything, import with a wrong and the right password. The review lists the changes, and marks an app that is not installed; cancelling it changes nothing. Cancel the file panel too.
- Settings: both languages, the three themes, the six icons, the password, launch at login.

To review only the interface, run `npm run dev` and open `/#menu`, `/#lock` or `/#general`. The answers are fictional and the password is `demo`.
