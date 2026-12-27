# Browser engine feasibility and validation

This document records what has actually been verified in this repository and what still requires runtime testing. It is intentionally conservative: a successful Windows build is not proof that the browser is usable or lightweight.

## Current verified state

- The `servo-experiment` crate depends on Servo `0.9.0`, Winit `0.30.13`, WebRender API `0.70`, and Rustls.
- The current executable creates a native Winit window, initializes Servo, creates one WebView, and paints frames.
- With no command-line URL, startup loads an embedded `data:` URL containing the local new-tab page. A website is not requested automatically at startup.
- The current page provides a search/address form, shortcut links, clock/date, and a small background selector.
- The Windows GitHub Actions workflow builds a release executable, packages a test installer with Inno Setup, and uploads it as an Actions artifact.
- The current workflow run for commit `8c3b35f2d537d98f5e9ed0fe2e70900a8ef08f4b` completed the build, installer, and artifact-upload steps successfully. This verifies compilation and packaging only; it does not verify startup on a user's PC.

## Important limitations in the current probe

- It is not yet a full browser shell: there is no native tab strip, address bar outside the page, back/forward/reload controls, bookmarks, history, downloads UI, settings window, or profile management.
- Search and shortcut navigation currently happen inside the embedded page.
- The probe uses a single WebView. Multiple tabs and lifecycle management are not implemented.
- A successful build does not establish compatibility with arbitrary websites, video playback, DRM, extensions, accessibility, or low-memory operation.
- The target machine's actual performance cannot be measured from GitHub Actions. It must be tested on the target Windows PC.

## Engine choice: what can and cannot be reused

### Servo path

Servo is already integrated as a native Rust engine in this branch. It avoids embedding the WebView2 control, but its website compatibility and resource usage must be measured before choosing it for the finished browser.

### Chromium / Yandex path

Yandex Browser is based on Chromium and includes Yandex-specific changes. The complete Yandex Browser engine is not available as a drop-in, independently redistributable library. Public Chromium source can be studied and built, but embedding Chromium through a project such as CEF is a separate, substantial integration and packaging task. It is not a small optimization switch, and it may increase the download size and memory footprint.

Do not copy proprietary Yandex binaries or assets into this project. Only use public source and components under their applicable licenses.

## Required validation before choosing an engine

Record results for both engines on the same machine, Windows version, display resolution, and test sites. Repeat each measurement after a clean reboot where practical.

| Test | What to record | Pass condition |
|---|---|---|
| Cold start | Seconds from launch to usable new-tab page | Starts reliably; target to be set after baseline |
| Idle memory | Process working set after 2 minutes on new tab | Lower and stable is better |
| One site | Working set and time to usable page on the same lightweight site | No crash; compare both engines |
| Several tabs | Memory with 3 identical pages | No runaway growth or crash |
| Interaction | Typing, scrolling, links, resize, back/forward | All implemented interactions work |
| Stability | 10 launches and 30 minutes browsing | No reproducible crash |
| Installer | Install, launch, uninstall | Clean install/uninstall without missing runtime errors |

For fair comparison, close other browsers and background applications and record the exact Windows build. Do not compare a debug build against a release build.

## Next engineering steps

1. Confirm the latest Actions run has fully completed and download the test installer artifact.
2. Run the installer on the target PC and save the diagnostic log from `%LOCALAPPDATA%\YandexRustPrivacy\servo-test.log`.
3. Test basic navigation and record startup time and memory before adding more UI.
4. Add proper browser chrome and navigation controls only after the engine probe is stable.
5. If Servo fails compatibility or performance tests, create a separate Chromium/CEF proof-of-concept branch and measure it under the same test matrix. Keep the existing WebView2 main branch intact until a replacement passes.

## Current conclusion

Servo is technically integrated far enough to compile and package a Windows test installer. Whether it is suitable as the final engine is **not yet established**. The next decisive evidence must come from running the installer on the target PC and comparing real memory, startup, stability, and website compatibility.

## Public technical references checked

- Servo Book: https://doc.servo.org/ — Servo supports 64-bit Windows, but the project states that making Servo consumable as a webview library is still ongoing. It currently points embedders toward its own shell/demo and community integrations. This reinforces that the present branch is an experiment, not a finished browser framework.
- Servo 0.9 API: https://doc.servo.org/servo/ — documents the `ServoBuilder`, `WebView`, and event-loop integration model used by this probe.
- CEF overview: https://chromiumembedded.github.io/cef/general_usage.html — CEF is specifically intended to embed Chromium in third-party applications and provides stable APIs and binary distributions.
- CEF architecture: https://chromiumembedded.github.io/cef/architecture.html — confirms its Chromium/Blink/V8 foundation and multi-process browser architecture.
- CEF build branches: https://chromiumembedded.github.io/cef/branches_and_building.html — CEF tracks Chromium branches and has its own build/deployment requirements.
- Chromium Blink overview: https://developer.chrome.com/docs/web-platform/blink — describes Blink's role in rendering and its use of V8 for JavaScript.

## Research conclusion

There are two credible paths to test, not one:

1. Continue the existing Servo proof-of-concept. This best preserves the Rust-first goal, but its embedding maturity and website compatibility are risks.
2. Build a separate CEF proof-of-concept. CEF is designed for embedding Chromium and is a more direct route to Chromium compatibility, but adds a C++ integration boundary, a sizeable runtime distribution, and ongoing Chromium security-update work.

Neither path can be called lighter without measurements. CEF is not the same as the proprietary Yandex Browser build; it provides Chromium, not Yandex's private modifications and services. Do not replace the current branch or main branch based on documentation alone.
