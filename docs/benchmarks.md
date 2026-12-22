# Performance

Swift 1.2.0 and Rust 2.0.0, release builds, measured in alternation on December 22, 2026. Same Apple silicon Mac with macOS 27, one 1920 x 1080 display, and the same list of fictional apps.

| | Swift 1.2.0 | Rust 2.0.0 | Better |
| --- | ---: | ---: | :-: |
| Protected app in front until it is covered | 165 ms | 47 ms | Rust, 3.5 times faster |
| Protected app in front until the password field is visible | 171 ms | 207 ms | Swift, 36 ms less |
| Return key to app uncovered | 45 ms | 63 ms | Swift, 18 ms less |
| Click on the menu bar icon until the panel is visible | 212 ms | 160 ms | Rust, 52 ms less |
| Click on the menu bar icon until its password field is visible | 216 ms | 237 ms | Swift, 21 ms less |
| Time to start | 108 ms | 125 ms | Swift, 17 ms less |
| Memory after start | 14 MB | 15 MB | Similar |
| CPU when idle, in 6 seconds | 0.01 s or less | 0.01 s or less | Similar |
| Memory with the lock screen open | 24 to 25 MB | 80 to 89 MB, web view included | Swift |
| Memory with the menu open | 24 to 26 MB | 70 to 72 MB, web view included | Swift |
| Memory with Settings open | 34 to 35 MB | 78 MB, web view included | Swift |
| Memory after closing the windows | 26 to 35 MB | 44 to 52 MB, WebKit helper included | Swift |
| App size | 1.1 MB | 8.8 MB | Swift |

## What it means

The app you protect is visible for much less time, because a native cover appears before the form.

The web view has a price: more memory while a window is open, a larger app, and a form that is ready a little later. WebKit also keeps one helper, about 13 MB, after the first window closes.

In Swift the password field did not have the keyboard when the lock screen appeared, so you had to click it first. In 2.0.0 you can type at once. That click is not part of the times above.

## Method

- Lock screen: 3 runs of 5 locks for each version. A test program opened a fictional app, waited for the cover, typed the password, and measured until it was uncovered. The table shows medians. The first lock after a start is slower: up to 340 ms in Swift and 317 ms in Rust until the field is visible.
- Menu: 3 runs of 4 openings. Start: 8 starts, until macOS reports that the app finished launching. Medians too.
- Memory: physical footprint, 2 rounds. Settings has fewer measurements: 3 in Swift, taken in an earlier session, and 1 in Rust. Treat it as approximate.

Not measured: CPU per action, several displays, Intel Macs, and battery use.
