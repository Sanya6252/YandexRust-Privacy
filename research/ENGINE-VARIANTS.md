# Two browser-engine variants

The project maintains two independent Windows test builds. They are alternatives, not engines loaded simultaneously in one process.

## Variant A — WebView2 (primary low-memory experiment)

- Browser logic and tab metadata: Rust.
- Rendering engine: Microsoft Edge WebView2 (Chromium-based).
- Browser chrome: injected JavaScript inside the active WebView.
- New-tab layout: local HTML/CSS.
- Only one live WebView is created. Inactive tabs are lightweight URL/history records and reload when selected.
- Advantage: uses the WebView2 runtime that may already be installed with Microsoft Edge; avoids bundling a full Chromium runtime.
- Trade-off: inactive pages are reloaded when switching tabs, so form state and scroll position are not retained.
- Runtime requirement: Microsoft Edge WebView2 Runtime.

This is the practical variant to test first on older Windows PCs. It is not guaranteed to be fast on a 2 GB machine.

## Variant B — ServoShell (Rust-native engine experiment)

- Rendering engine: Servo 0.9.0.
- Browser shell: upstream ServoShell desktop UI, patched in Rust/egui for YandexRust branding, Russian address placeholder, home navigation and a native new-tab page.
- Windows x64 CI has successfully built ServoShell and packaged a graphical Inno Setup installer.
- Advantage: a native Rust browser engine and native application UI; does not embed the system WebView2 control.
- Trade-off: Servo website compatibility, GPU/driver compatibility, cold-start time and RAM footprint are not yet established on the target PC. The build downloads and packages a substantially larger runtime.

This is the experimental variant. Do not assume it is faster or more compatible than WebView2 until both have been measured on the same PC.

## Use of the supplied Yandex.exe

Static analysis is recorded in [YANDEX-LITE-INSTALLER-ANALYSIS.md](YANDEX-LITE-INSTALLER-ANALYSIS.md). The supplied file is a Lite Installer/bootstrapper, not the browser source tree. It provides version metadata and installer/download references. The screenshot supplied with it is the visual target. Browser features will be independently implemented rather than copied from proprietary Yandex binaries or source.

## Comparison protocol

On the same Windows PC, test both release builds after a clean restart:

1. Cold launch time until the new-tab UI accepts input.
2. Idle memory after two minutes on the new-tab page.
3. Memory and load time after opening the same lightweight website.
4. Three tabs, including switching between them.
5. Scroll, keyboard input, back/forward, page resize and normal navigation.
6. Repeat launches and note GPU/driver failures.

Record the PC model, RAM, Windows version, GPU model/driver, launch time and working set. CI compilation success is not a runtime benchmark.
