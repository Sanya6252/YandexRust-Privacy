#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy},
    window::{Window, WindowId},
};
use wry::{
    dpi::{LogicalPosition, LogicalSize as WebLogicalSize},
    Rect, WebView, WebViewBuilder,
};

const TOOLBAR_HEIGHT: f64 = 112.0;
const HOME_URL: &str = "https://ya.ru";

const TOOLBAR_HTML: &str = r#"<!doctype html>
<html lang="ru">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<style>
*{box-sizing:border-box}html,body{margin:0;width:100%;height:100%;overflow:hidden}
body{font:14px -apple-system,BlinkMacSystemFont,"Segoe UI",Arial,sans-serif;background:#f4f5f7;color:#202124}
.tabs{height:39px;display:flex;align-items:end;padding:0 12px;gap:7px;background:#e9ebef}
.tab{height:32px;min-width:170px;max-width:250px;padding:0 14px;display:flex;align-items:center;gap:9px;background:#fff;border-radius:10px 10px 0 0;color:#24262a}
.dot{width:9px;height:9px;border-radius:50%;background:#fc3f1d}.tab span{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.plus{border:0;background:transparent;font-size:23px;color:#666;padding:0 7px;cursor:pointer}
.toolbar{height:61px;display:flex;align-items:center;gap:9px;padding:0 15px;background:#fff;border-bottom:1px solid #e5e7eb}
.nav{width:34px;height:34px;border:0;border-radius:50%;background:transparent;color:#4b5563;font-size:20px;cursor:pointer}
.nav:hover,.round:hover{background:#eef0f3}
.address-wrap{height:40px;display:flex;align-items:center;flex:1;min-width:100px;border:1px solid #e2e5e9;border-radius:13px;background:#f5f6f8;padding:0 12px;gap:9px}
.lock{color:#7b8490;font-size:14px}
input{border:0;outline:0;background:transparent;width:100%;font-size:14px;color:#24262a}
.round{width:34px;height:34px;border:0;border-radius:50%;background:transparent;color:#4b5563;font-size:17px;cursor:pointer}
.y-mark{font-weight:800;color:#fc3f1d;font-size:19px}
</style></head>
<body>
<div class="tabs"><div class="tab"><i class="dot"></i><span>Новая вкладка — ЯRust</span></div><button class="plus" title="Новая вкладка" onclick="send('newtab')">+</button></div>
<div class="toolbar">
<button class="nav" title="Назад" onclick="send('back')">‹</button>
<button class="nav" title="Вперёд" onclick="send('forward')">›</button>
<button class="nav" title="Обновить" onclick="send('reload')">↻</button>
<div class="address-wrap"><span class="lock">⌕</span><input id="address" spellcheck="false" autocomplete="off" placeholder="Введите адрес или поисковый запрос" onkeydown="if(event.key==='Enter')go()"></div>
<button class="round" title="Домой" onclick="send('home')">⌂</button>
<button class="round" title="Открыть" onclick="go()">➜</button>
<span class="y-mark">Я</span>
</div>
<script>
function send(s){if(window.ipc)window.ipc.postMessage(s)}
function go(){let v=document.getElementById('address').value.trim();if(v)send('navigate:'+encodeURIComponent(v))}
document.getElementById('address').addEventListener('focus',e=>e.target.select());
</script></body></html>"#;

enum BrowserEvent {
    Navigate(String),
    Back,
    Forward,
    Reload,
    Home,
    NewTab,
}

struct BrowserApp {
    window: Option<Window>,
    toolbar: Option<WebView>,
    page: Option<WebView>,
    proxy: EventLoopProxy<BrowserEvent>,
}

impl BrowserApp {
    fn new(proxy: EventLoopProxy<BrowserEvent>) -> Self {
        Self { window: None, toolbar: None, page: None, proxy }
    }

    fn bounds(&self, width: f64, height: f64) -> (Rect, Rect) {
        let toolbar = Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: WebLogicalSize::new(width, TOOLBAR_HEIGHT).into(),
        };
        let page = Rect {
            position: LogicalPosition::new(0.0, TOOLBAR_HEIGHT).into(),
            size: WebLogicalSize::new(width, (height - TOOLBAR_HEIGHT).max(1.0)).into(),
        };
        (toolbar, page)
    }

    fn navigate(&self, value: &str) {
        let input = value.trim();
        if input.is_empty() { return; }
        let url = if input.starts_with("https://") || input.starts_with("http://") {
            input.to_string()
        } else if input.contains('.') && !input.contains(' ') {
            format!("https://{input}")
        } else {
            format!("https://yandex.ru/search/?text={}", percent_encode(input))
        };
        if let Some(page) = &self.page {
            if let Err(error) = page.load_url(&url) {
                eprintln!("Не удалось открыть страницу: {error}");
            }
        }
    }

    fn handle(&self, event: BrowserEvent) {
        match event {
            BrowserEvent::Navigate(url) => self.navigate(&url),
            BrowserEvent::Back => if let Some(p) = &self.page { let _ = p.go_back(); },
            BrowserEvent::Forward => if let Some(p) = &self.page { let _ = p.go_forward(); },
            BrowserEvent::Reload => if let Some(p) = &self.page { let _ = p.reload(); },
            BrowserEvent::Home => if let Some(p) = &self.page { let _ = p.load_url(HOME_URL); },
            BrowserEvent::NewTab => if let Some(p) = &self.page { let _ = p.load_url(HOME_URL); },
        }
    }
}

impl ApplicationHandler<BrowserEvent> for BrowserApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() { return; }

        let attrs = Window::default_attributes()
            .with_title("ЯRust — браузер")
            .with_inner_size(LogicalSize::new(1180.0, 760.0))
            .with_min_inner_size(LogicalSize::new(720.0, 480.0));

        let window = match event_loop.create_window(attrs) {
            Ok(w) => w,
            Err(e) => { eprintln!("Ошибка создания окна: {e}"); event_loop.exit(); return; }
        };

        let size = window.inner_size();
        let scale = window.scale_factor();
        let width = size.width as f64 / scale;
        let height = size.height as f64 / scale;
        let (toolbar_bounds, page_bounds) = self.bounds(width, height);

        let proxy = self.proxy.clone();
        let toolbar = match WebViewBuilder::new()
            .with_html(TOOLBAR_HTML)
            .with_bounds(toolbar_bounds)
            .with_ipc_handler(move |request| {
                let message = request.body().as_str();
                let event = if let Some(encoded) = message.strip_prefix("navigate:") {
                    BrowserEvent::Navigate(percent_decode(encoded))
                } else {
                    match message {
                        "back" => BrowserEvent::Back,
                        "forward" => BrowserEvent::Forward,
                        "reload" => BrowserEvent::Reload,
                        "home" => BrowserEvent::Home,
                        "newtab" => BrowserEvent::NewTab,
                        _ => return,
                    }
                };
                let _ = proxy.send_event(event);
            })
            .build_as_child(&window) {
                Ok(w) => w,
                Err(e) => { eprintln!("Не удалось создать панель браузера: {e}"); event_loop.exit(); return; }
            };

        let page = match WebViewBuilder::new()
            .with_url(HOME_URL)
            .with_bounds(page_bounds)
            .build_as_child(&window) {
                Ok(w) => w,
                Err(e) => { eprintln!("Не удалось запустить WebView2. Установите Microsoft Edge WebView2 Runtime: {e}"); event_loop.exit(); return; }
            };

        self.toolbar = Some(toolbar);
        self.page = Some(page);
        self.window = Some(window);
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: BrowserEvent) {
        self.handle(event);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(window) = &self.window {
                    let scale = window.scale_factor();
                    let width = size.width as f64 / scale;
                    let height = size.height as f64 / scale;
                    let (toolbar_bounds, page_bounds) = self.bounds(width, height);
                    if let Some(toolbar) = &self.toolbar { let _ = toolbar.set_bounds(toolbar_bounds); }
                    if let Some(page) = &self.page { let _ = page.set_bounds(page_bounds); }
                }
            }
            _ => {}
        }
    }
}

fn percent_encode(input: &str) -> String {
    let mut out = String::new();
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = u8::from_str_radix(&input[i + 1..i + 3], 16) {
                out.push(hex);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn main() {
    let event_loop = EventLoop::<BrowserEvent>::with_user_event()
        .build()
        .expect("Не удалось создать цикл событий Windows");
    let proxy = event_loop.create_proxy();
    let mut app = BrowserApp::new(proxy);
    if let Err(error) = event_loop.run_app(&mut app) {
        eprintln!("Ошибка приложения: {error}");
    }
}
