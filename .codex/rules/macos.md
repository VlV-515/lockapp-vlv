# macOS Rules

- Rules without macOS go to `crates/core`, which forbids `unsafe`.
- Every `unsafe` block in `src-tauri` states why it is sound.
- Touch windows and AppKit objects only on the main thread. Call Keychain from another one, because it can wait for the user.
- The lock screen has native covers that do not depend on the web view. Keep it that way: if the page fails, the app stays covered.
- The lock screen activates the app, so nothing typed reaches another one. Unlocking brings the protected app back to the front.
- Watch apps with `NSWorkspace` notifications, without polling.
- Use `SMAppService` for launch at login, and show its errors.
- Destroy web views when their window closes.
- Do not open the packaged app unless explicitly requested.
