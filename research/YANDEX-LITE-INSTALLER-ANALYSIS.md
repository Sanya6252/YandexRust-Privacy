# Yandex Browser Lite Installer — static analysis notes

Input reviewed: `Yandex.exe`, supplied in the project conversation.

## File facts

- SHA-256: `4684db39a04c6f17d543f863b1f5a41e928b9a8df88d9609e2e35ad3bd1a2d23`
- PE format: `PE32`, Windows GUI, Intel 386 / 32-bit executable.
- File size: approximately 13 MiB.
- Version resource strings:
  - `ProductYandexVersion = 26.12.1.2556`
  - `ProductVersion = 26.12.1.2556`
  - `ProductChromiumVersion = 156.0.8078.129`
- Embedded text identifies it as `Yandex.Browser lite installer`.

The PE32/x86 property describes the installer executable. It does **not** prove that the browser it downloads is 32-bit.

## Installer behaviour visible from static inspection

The executable contains installer logic and references including:

- `liteinstall`
- `browser-setup.arc`
- `installerdata`
- `https://storage.ape.yandex.net/get/browser/install`
- `https://api.browser.yandex.net/configs-v2/all_zip`
- `https://api.browser.yandex.net/configs/all_zip`
- `https://download.cdn.yandex.net/browser-partners/_xp_builds/browser-setup.arc`

It also includes references to version/configuration metadata such as `ProductVersion`, `ProductChromiumVersion`, and `ProductYandexVersion`.

## What this tells the Rust project

This file is a network bootstrapper. It contains code for the installer, metadata, resource data and URLs used to retrieve the browser package. It does not contain a complete readable copy of the Yandex Browser source tree, nor a standalone copy of the complete Chromium/Yandex rendering engine that can be translated to Rust.

The correct use of this file is as a reference for:
- release/version identification;
- understanding that the installer retrieves a separate browser package;
- identifying the Chromium/Yandex version pairing in this supplied installer;
- documenting the kind of components and update/configuration flow that a separate browser implementation would need.

It is not a source-code migration input. Do not copy Yandex proprietary binaries, private code, or bundled branding assets into a distributable build. Reimplement observable browser behaviour independently and use assets only where their licence permits.

## Visual specification supplied separately

The accompanying screenshot is the UI reference for the browser shell and new-tab page. It shows a tab strip, address/search field, navigation controls, profile/menu area, download/extension shortcuts, left-side feature rail, central clock/date, central search, action chips, quick-access tiles and a content/recommendation area. These are implementation targets, not source files extracted from this installer.
