# YandexRust Privacy — Chromium engine experiment

This branch is an isolated proof-of-integration for Chromium Embedded Framework (CEF) through Kurogane.

## What this experiment tests

- Starting a native Windows app from Rust.
- Bundling a Chromium runtime with the app.
- Rendering a local Russian-language start page.
- Navigating from that page to public websites and Yandex search.

## Important limitations

- This is **not** a replacement for the main browser and does not change `main`.
- It is not yet a full browser shell: no persistent tab strip, address bar while browsing, bookmarks, history, downloads, extension manager or profile migration.
- Kurogane is a young beta project and its own documentation describes memory use as high. It may be unsuitable for the target legacy PC with 2 GB RAM. No performance or memory improvement is claimed.
- The Windows CI build can verify compilation and packaging, but cannot prove compatibility with the user's particular GPU/driver. The resulting app must be tested on a real PC.
- Do not merge this experiment into `main` until startup, navigation, security sandboxing, memory use and stability have been tested.

Kurogane documentation: https://kurogane-rs.org/docs
