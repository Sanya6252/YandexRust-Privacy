# Servo engine migration experiment

This branch is an isolated Windows x64 integration probe for replacing the WebView2 engine with Servo.
The existing `main` branch remains untouched until this probe builds and the browser UI can be ported.

## What this probe verifies

- Creates a native Winit window.
- Initializes Servo's `ServoBuilder` and `WindowRenderingContext`.
- Creates a real Servo `WebView`.
- Opens a local browser-style new-tab page on startup; no external website is loaded automatically.
- The start page has a search/address field and shortcut tiles. A site opens only after a user action.
- Runs Servo's event loop and paints frames.
- Forwards mouse-wheel input and window resizing.

## Build and run

Requires a current stable Rust toolchain (Servo 0.9 requires Rust 1.88 or newer) and a Windows x64 development environment.

```powershell
cargo run --release --manifest-path servo-experiment/Cargo.toml
```

For engine testing only, an explicit URL can be supplied:

```powershell
cargo run --release --manifest-path servo-experiment/Cargo.toml -- https://example.com/
```

A Windows GitHub Actions workflow runs `cargo check` for this branch.

## Migration status

This is an engine proof-of-integration, not yet the finished browser migration. The existing browser chrome, tabs, navigation controls, bookmarks, history, persistence, keyboard and pointer input still need to be ported to Servo. WebView2 remains on `main` until the Servo path is validated.

Servo's embedding API is still evolving. No RAM reduction is claimed until it is measured on the target PC.
