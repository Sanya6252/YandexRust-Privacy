#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use kurogane::App;

fn main() {
    // This is an isolated engine probe. It does not replace the main browser.
    App::new("content").run_or_exit();
}
