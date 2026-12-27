#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId},
};
use wry::{WebView, WebViewBuilder};

#[derive(Default)]
struct BrowserApp {
    window: Option<Window>,
    webview: Option<WebView>,
}

impl ApplicationHandler for BrowserApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attributes = Window::default_attributes()
            .with_title("ЯRust — браузер")
            .with_inner_size(LogicalSize::new(1180.0, 760.0))
            .with_min_inner_size(LogicalSize::new(720.0, 480.0));

        let window = match event_loop.create_window(attributes) {
            Ok(window) => window,
            Err(error) => {
                eprintln!("Не удалось создать окно: {error}");
                event_loop.exit();
                return;
            }
        };

        // Wry uses the installed Microsoft Edge WebView2 Runtime on Windows.
        // The website is rendered inside this application, not in an external browser.
        match WebViewBuilder::new()
            .with_url("https://ya.ru")
            .build(&window)
        {
            Ok(webview) => {
                self.webview = Some(webview);
                self.window = Some(window);
            }
            Err(error) => {
                eprintln!(
                    "Не удалось запустить WebView2. Проверьте, установлен ли Microsoft Edge WebView2 Runtime. Ошибка: {error}"
                );
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if let WindowEvent::CloseRequested = event {
            event_loop.exit();
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().expect("Не удалось создать цикл событий Windows");
    let mut app = BrowserApp::default();

    if let Err(error) = event_loop.run_app(&mut app) {
        eprintln!("Ошибка приложения: {error}");
    }
}
