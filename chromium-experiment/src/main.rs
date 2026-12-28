#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use kurogane::{App, GpuMode, WindowOptions};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

fn diagnostic_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("YandexRustPrivacy").join("Chromium")
}

fn write_log(message: &str) {
    let dir = diagnostic_dir();
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join("chromium-startup.log");
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{}", message);
    }
}

#[cfg(target_os = "windows")]
fn show_startup_error(message: &str) {
    use std::iter::once;
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            hwnd: *mut std::ffi::c_void,
            text: *const u16,
            caption: *const u16,
            kind: u32,
        ) -> i32;
    }

    let text: Vec<u16> = std::ffi::OsStr::new(message)
        .encode_wide()
        .chain(once(0))
        .collect();
    let caption: Vec<u16> = std::ffi::OsStr::new("YandexRust Privacy — ошибка запуска")
        .encode_wide()
        .chain(once(0))
        .collect();

    // SAFETY: both UTF-16 strings are NUL-terminated and remain alive for the call.
    unsafe {
        let _ = MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            caption.as_ptr(),
            0x10,
        );
    }
}

#[cfg(not(target_os = "windows"))]
fn show_startup_error(message: &str) {
    eprintln!("{message}");
}

fn main() {
    write_log("=== Chromium process started ===");

    let log_file = diagnostic_dir().join("cef-debug.log");
    let app = App::new("content")
        .window(
            WindowOptions::new()
                .title("YandexRust Privacy — Chromium")
                .size(1100, 760),
        )
        // Compatibility build: use SwiftShader rather than depending on an
        // unknown or outdated GPU driver. This is diagnostic, not a speed boost.
        .gpu_mode(GpuMode::Software)
        .chromium_flag("enable-logging")
        .chromium_flag_with_value("log-file", log_file.to_string_lossy().to_string());

    write_log("Starting CEF with software rendering (SwiftShader).");

    match app.run() {
        Ok(()) => write_log("Browser message loop exited normally."),
        Err(error) => {
            let mut details = format!("Browser startup failed: {error}");
            let mut cause = std::error::Error::source(&error);
            while let Some(source) = cause {
                details.push_str(&format!("\nCaused by: {source}"));
                cause = source.source();
            }
            write_log(&details);
            show_startup_error(&format!(
                "{details}\n\nПодробный журнал: {}",
                log_file.display()
            ));
        }
    }
}
