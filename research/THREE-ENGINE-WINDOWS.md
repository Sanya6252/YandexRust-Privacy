# Three-engine feasibility for Windows

This document records what "use all three engines" can realistically mean for the Windows version of YandexRust Privacy.

## 1. Chromium / WebView2 — embeddable desktop backend

Status: existing integrated prototype.

- Wry hosts Microsoft Edge WebView2 in the native Rust window.
- WebView2 is Chromium-based and intended for embedding web content into native Windows applications.
- This remains the practical compatibility-first Windows backend.
- The project should keep one live WebView in low-memory mode and avoid starting another engine in parallel.

Official documentation: https://learn.microsoft.com/en-us/microsoft-edge/webview2/

## 2. Servo — Rust-native desktop backend

Status: existing separate ServoShell experiment.

- Servo is developed in Rust and lists 64-bit Windows among its supported platforms.
- Servo's current documentation says the recommended desktop browser is ServoShell; consuming it as a WebView library is still work in progress.
- ServoShell is therefore kept as a separate Windows build for now, rather than pretending it is already a drop-in Wry backend.
- It must be tested on real hardware for site compatibility, GPU drivers, cold-start time, RAM and crashes.

Official docs: https://book.servo.org/ and https://doc.servo.org/

## 3. Gecko / Firefox — Windows desktop experiment only

Status: not integrated; do not label it as an embedded Windows backend.

- Mozilla documents GeckoView as an Android embedding library.
- The maintained official GeckoView project describes itself as components for embedding Gecko in Android apps.
- Mozilla's historical XULRunner embedding runtime was discontinued; the old Gecko SDK/XULRunner path is not a suitable maintained basis for a new Windows browser.
- Firefox itself can be tested as a separate process, but that is not the same as embedding a Gecko rendering surface in the YandexRust window.

Official docs:
- https://source.firefox.dev/docs/mobile/android/geckoview/index.html
- https://github.com/mozilla/geckoview
- https://bugzilla.mozilla.org/show_bug.cgi?id=1187803

### Practical third-engine test

A Gecko trial on Windows should initially be a separate Firefox-based test process. It may be used for page compatibility and performance comparison, but:
- it opens a separate Firefox window;
- it does not share YandexRust's native tab strip or profile automatically;
- it must not be presented as a fully integrated third rendering backend;
- no Firefox executable or Mozilla runtime should be silently bundled or installed.

A future embedded Gecko backend would require a maintained and supportable Windows embedding API. Until then, a fragile HWND re-parenting hack or private Gecko internals are explicitly out of scope.

## Recommended project architecture

Keep a common Rust browser shell and define a backend boundary around navigation, page lifecycle, input, and diagnostics. Implemented backends remain separate until they pass a capability and lifecycle test suite.

| Engine | Windows status | Project role |
|---|---|---|
| Chromium / WebView2 | Embedded | Main compatibility build |
| Servo | Separate ServoShell app | Rust-native experimental build |
| Gecko / Firefox | Separate process only | Compatibility/performance experiment |

Never run all three engines at the same time in the low-memory profile. Engine switching should close the previous engine cleanly before launching another.
