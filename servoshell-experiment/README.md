# ServoShell Yandex UI experiment

This branch evaluates the upstream ServoShell desktop browser as the foundation
for YandexRust Privacy.

Why this experiment exists:
- Servo's direct embedding API is still evolving.
- ServoShell already contains a native address field, navigation controls, tabs,
  page titles, favicons, and event handling.
- This is a more complete base than a one-WebView proof-of-concept.

The Windows workflow checks out the official Servo `v0.9.0` source, applies the
project's Rust/egui desktop UI patch, and builds the ServoShell package into a
test installer.

The new-tab screen is now drawn by the native Rust/egui application UI:
- no HTML page is loaded for the start screen;
- the search field and quick-access tiles navigate the active browser tab;
- the toolbar and tab strip remain part of the desktop application.

Current limitations:
- This is a test foundation, not a finished Yandex Browser replacement.
- It does not yet include a complete bookmark/history/download manager,
  extension store, translation UI, sync, or Yandex account integration.
- Servo compatibility and memory footprint must be measured on actual older
  hardware. A successful CI build says nothing about runtime performance on a
  2 GB PC.
- The previous direct Servo probe remains on `servo-engine-experiment`.
- The stable `main` branch is not changed by this experiment.

Servo source is used under the Mozilla Public License 2.0. The official source
and license are preserved in the upstream checkout used by the build workflow.
