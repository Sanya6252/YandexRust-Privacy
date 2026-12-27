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

const TOOLBAR_HEIGHT: f64 = 108.0;
const HOME_URL: &str = "https://ya.ru";

const TOOLBAR_HTML: &str = r#"<!doctype html>
<html lang="ru"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<style>
*{box-sizing:border-box}html,body{margin:0;width:100%;height:100%;overflow:hidden}
body{font:14px "Segoe UI",Arial,sans-serif;background:#f2f3f5;color:#202124}
.tabs{height:42px;display:flex;align-items:end;padding:0 12px;gap:6px;background:#e8eaf0;overflow:hidden}
.tab{height:34px;min-width:130px;max-width:230px;padding:0 10px 0 13px;display:flex;align-items:center;gap:8px;background:#f7f8fa;border-radius:10px 10px 0 0;color:#292b30;cursor:pointer}
.tab.active{background:#fff}.tabname{flex:1;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.favicon{width:9px;height:9px;border-radius:50%;background:#fc3f1d;flex:none}
.close{border:0;background:transparent;color:#818792;border-radius:50%;font-size:15px;width:22px;height:22px;cursor:pointer}
.close:hover{background:#e8eaf0}.plus{height:30px;width:30px;border:0;border-radius:50%;background:transparent;font-size:22px;color:#555;cursor:pointer;flex:none}
.plus:hover,.nav:hover,.round:hover{background:#e9edf2}
.toolbar{height:66px;display:flex;align-items:center;gap:8px;padding:0 15px;background:#fff;border-bottom:1px solid #e4e6eb}
.nav{width:34px;height:34px;border:0;border-radius:50%;background:transparent;color:#4b5563;font-size:20px;cursor:pointer;flex:none}
.address-wrap{height:40px;display:flex;align-items:center;flex:1;min-width:80px;border:1px solid #e2e5e9;border-radius:14px;background:#f4f5f7;padding:0 13px;gap:9px}
.address-wrap:focus-within{background:#fff;border-color:#aab8d2;box-shadow:0 0 0 2px #e6edfa}
input{border:0;outline:0;background:transparent;width:100%;font-size:14px;color:#24262a}
.round{width:34px;height:34px;border:0;border-radius:50%;background:transparent;color:#4b5563;font-size:18px;cursor:pointer;flex:none}
.menu{width:34px;height:34px;border:0;border-radius:50%;background:transparent;font-size:20px;color:#555;cursor:pointer}
</style></head><body>
<div class="tabs" id="tabs"><div class="tab active"><i class="favicon"></i><span class="tabname">Яндекс</span></div><button class="plus" onclick="send('newtab')" title="Новая вкладка">+</button></div>
<div class="toolbar">
<button class="nav" title="Назад" onclick="send('back')">‹</button><button class="nav" title="Вперёд" onclick="send('forward')">›</button><button class="nav" title="Обновить" onclick="send('reload')">↻</button>
<div class="address-wrap"><span style="color:#7b8490">⌕</span><input id="address" spellcheck="false" autocomplete="off" placeholder="Введите адрес или поисковый запрос" onkeydown="if(event.key==='Enter')go()"></div>
<button class="round" title="Домой" onclick="send('home')">⌂</button><button class="round" title="Открыть" onclick="go()">➜</button>
<button class="menu" title="Меню" onclick="send('menu')">⋮</button>
</div>
<script>
function send(s){if(window.ipc)window.ipc.postMessage(s)}
function go(){let v=document.getElementById('address').value.trim();if(v)send('navigate:'+encodeURIComponent(v))}
function renderTabs(count,active){
 const root=document.getElementById('tabs');root.innerHTML='';
 for(let i=0;i<count;i++){
  const tab=document.createElement('div');tab.className='tab'+(i===active?' active':'');
  tab.innerHTML='<i class="favicon"></i><span class="tabname">Вкладка '+(i+1)+'</span><button class="close" title="Закрыть">×</button>';
  tab.onclick=()=>send('switch:'+i);
  tab.querySelector('.close').onclick=(e)=>{e.stopPropagation();send('close:'+i)};
  root.appendChild(tab);
 }
 const plus=document.createElement('button');plus.className='plus';plus.title='Новая вкладка';plus.textContent='+';plus.onclick=()=>send('newtab');root.appendChild(plus);
}
document.getElementById('address').addEventListener('focus',e=>e.target.select());
</script></body></html>"#;

enum BrowserEvent {
    Navigate(String), Back, Forward, Reload, Home, NewTab,
    SwitchTab(usize), CloseTab(usize),
}

struct Tab { view: WebView }

struct BrowserApp {
    window: Option<Window>,
    toolbar: Option<WebView>,
    tabs: Vec<Tab>,
    active: usize,
    proxy: EventLoopProxy<BrowserEvent>,
}

impl BrowserApp {
    fn new(proxy: EventLoopProxy<BrowserEvent>) -> Self {
        Self { window: None, toolbar: None, tabs: Vec::new(), active: 0, proxy }
    }

    fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
        Rect {
            position: LogicalPosition::new(x, y).into(),
            size: WebLogicalSize::new(width.max(1.0), height.max(1.0)).into(),
        }
    }

    fn dimensions(&self) -> (f64, f64) {
        let window = self.window.as_ref().unwrap();
        let size = window.inner_size();
        let scale = window.scale_factor();
        (size.width as f64 / scale, size.height as f64 / scale)
    }

    fn layout_tabs(&self) {
        let (width, height) = self.dimensions();
        for (index, tab) in self.tabs.iter().enumerate() {
            let bounds = if index == self.active {
                Self::rect(0.0, TOOLBAR_HEIGHT, width, height - TOOLBAR_HEIGHT)
            } else {
                Self::rect(-10000.0, -10000.0, 1.0, 1.0)
            };
            let _ = tab.view.set_bounds(bounds);
        }
    }

    fn render_tabs(&self) {
        if let Some(toolbar) = &self.toolbar {
            let script = format!("renderTabs({},{});", self.tabs.len(), self.active);
            let _ = toolbar.evaluate_script(&script);
        }
    }

    fn create_tab(&mut self, event_loop: &ActiveEventLoop, url: &str) {
        let Some(window) = self.window.as_ref() else { return; };
        let (width, height) = self.dimensions();
        let proxy = self.proxy.clone();
        let initial_bounds = Self::rect(0.0, TOOLBAR_HEIGHT, width, height - TOOLBAR_HEIGHT);
        let builder = WebViewBuilder::new()
            .with_url(url)
            .with_bounds(initial_bounds)
            .with_ipc_handler(move |request| {
                let message = request.body().as_str();
                let event = if let Some(encoded) = message.strip_prefix("navigate:") {
                    BrowserEvent::Navigate(percent_decode(encoded))
                } else if let Some(index) = message.strip_prefix("switch:").and_then(|v| v.parse().ok()) {
                    BrowserEvent::SwitchTab(index)
                } else if let Some(index) = message.strip_prefix("close:").and_then(|v| v.parse().ok()) {
                    BrowserEvent::CloseTab(index)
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
            });
        match builder.build_as_child(window) {
            Ok(view) => {
                self.tabs.push(Tab { view });
                self.active = self.tabs.len() - 1;
                self.layout_tabs();
                self.render_tabs();
            }
            Err(error) => {
                eprintln!("Не удалось создать вкладку WebView2: {error}");
                event_loop.exit();
            }
        }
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
        if let Some(tab) = self.tabs.get(self.active) {
            let _ = tab.view.load_url(&url);
        }
    }

    fn handle(&mut self, event_loop: &ActiveEventLoop, event: BrowserEvent) {
        match event {
            BrowserEvent::Navigate(value) => self.navigate(&value),
            BrowserEvent::Back => if let Some(t) = self.tabs.get(self.active) { let _ = t.view.go_back(); },
            BrowserEvent::Forward => if let Some(t) = self.tabs.get(self.active) { let _ = t.view.go_forward(); },
            BrowserEvent::Reload => if let Some(t) = self.tabs.get(self.active) { let _ = t.view.reload(); },
            BrowserEvent::Home => if let Some(t) = self.tabs.get(self.active) { let _ = t.view.load_url(HOME_URL); },
            BrowserEvent::NewTab => self.create_tab(event_loop, HOME_URL),
            BrowserEvent::SwitchTab(index) => {
                if index < self.tabs.len() { self.active = index; self.layout_tabs(); self.render_tabs(); }
            }
            BrowserEvent::CloseTab(index) => {
                if self.tabs.len() > 1 && index < self.tabs.len() {
                    self.tabs.remove(index);
                    if self.active > index { self.active -= 1; }
                    else if self.active >= self.tabs.len() { self.active = self.tabs.len() - 1; }
                    self.layout_tabs();
                    self.render_tabs();
                }
            }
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
        self.window = Some(window);
        let (width, _) = self.dimensions();
        let toolbar_bounds = Self::rect(0.0, 0.0, width, TOOLBAR_HEIGHT);
        let proxy = self.proxy.clone();
        let toolbar = match WebViewBuilder::new()
            .with_html(TOOLBAR_HTML)
            .with_bounds(toolbar_bounds)
            .with_ipc_handler(move |request| {
                let message = request.body().as_str();
                let event = if let Some(encoded) = message.strip_prefix("navigate:") {
                    BrowserEvent::Navigate(percent_decode(encoded))
                } else if let Some(index) = message.strip_prefix("switch:").and_then(|v| v.parse().ok()) {
                    BrowserEvent::SwitchTab(index)
                } else if let Some(index) = message.strip_prefix("close:").and_then(|v| v.parse().ok()) {
                    BrowserEvent::CloseTab(index)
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
            .build_as_child(self.window.as_ref().unwrap()) {
                Ok(view) => view,
                Err(e) => { eprintln!("Не удалось создать панель браузера: {e}"); event_loop.exit(); return; }
            };
        self.toolbar = Some(toolbar);
        self.create_tab(event_loop, HOME_URL);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: BrowserEvent) {
        self.handle(event_loop, event);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(window) = &self.window {
                    let scale = window.scale_factor();
                    let width = size.width as f64 / scale;
                    let height = size.height as f64 / scale;
                    if let Some(toolbar) = &self.toolbar {
                        let _ = toolbar.set_bounds(Self::rect(0.0, 0.0, width, TOOLBAR_HEIGHT));
                    }
                    let _ = size;
                    let _ = height;
                    self.layout_tabs();
                }
            }
            _ => {}
        }
    }
}

fn percent_encode(input: &str) -> String {
    let mut out = String::new();
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) { out.push(byte as char); }
        else { out.push_str(&format!("%{byte:02X}")); }
    }
    out
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(value) = u8::from_str_radix(&input[i + 1..i + 3], 16) {
                out.push(value); i += 3; continue;
            }
        }
        out.push(bytes[i]); i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn main() {
    let event_loop = EventLoop::<BrowserEvent>::with_user_event().build()
        .expect("Не удалось создать цикл событий Windows");
    let proxy = event_loop.create_proxy();
    let mut app = BrowserApp::new(proxy);
    if let Err(error) = event_loop.run_app(&mut app) {
        eprintln!("Ошибка приложения: {error}");
    }
}
