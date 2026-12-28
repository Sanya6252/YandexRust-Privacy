#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use std::{
    backtrace::Backtrace,
    cell::{Cell, RefCell},
    error::Error,
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};

use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
use std::str::FromStr;

use euclid::Scale;
use keyboard_types::{Code as ServoCode, Key as ServoKey, KeyState, Location as ServoKeyLocation};
use servo::input_events::{
    KeyboardEvent as ServoKeyboardEvent,
    MouseButton as ServoMouseButton,
    MouseButtonAction as ServoMouseButtonAction,
    MouseButtonEvent as ServoMouseButtonEvent,
    MouseMoveEvent as ServoMouseMoveEvent,
};
use servo::{
    InputEvent, Modifiers, Servo, ServoBuilder, WebView, WebViewBuilder,
    WheelDelta, WheelEvent, WheelMode, RenderingContext, WindowRenderingContext,
};
use tracing::warn;
use url::Url;
use webrender_api::units::DevicePoint;
use winit::{
    application::ApplicationHandler,
    event::{ElementState, MouseButton as WinitMouseButton, MouseScrollDelta, WindowEvent},
    event_loop::EventLoop,
    raw_window_handle::{HasDisplayHandle, HasWindowHandle},
    keyboard::{Key as WinitKey, KeyLocation as WinitKeyLocation, PhysicalKey},
    window::Window,
};

fn diagnostic_log_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("YandexRustPrivacy")
        .join("servo-test.log")
}

fn log_line(message: &str) {
    let path = diagnostic_log_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_secs())
        .unwrap_or_default();
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "[{timestamp}] {message}");
    }
}

fn report_startup_error(title: &str, message: &str) {
    log_line(&format!("ERROR — {title}: {message}"));
    let text = format!(
        "{message}\n\nЖурнал диагностики: {}",
        diagnostic_log_path().display()
    );
    let text_w: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let title_w: Vec<u16> = format!("{title}\0").encode_utf16().collect();
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text_w.as_ptr(),
            title_w.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

const HOME_HTML: &str = r#"<!doctype html>
<html lang="ru"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Новая вкладка — YandexRust</title>
<style>
:root{color-scheme:light;--ink:#24272d;--muted:#737b87;--line:#e6e8ec;--panel:#ffffffee;--accent:#fc3f1d}
*{box-sizing:border-box}html,body{margin:0;min-height:100%;font-family:Arial,"Segoe UI",sans-serif;color:var(--ink)}
body{min-height:100vh;background:radial-gradient(ellipse at 18% 12%,#fff 0,transparent 36%),linear-gradient(135deg,#e6edf6 0%,#f1f1f4 52%,#e3eaf2 100%);padding:24px 34px 50px;transition:background .2s}
body[data-wall="blue"]{background:linear-gradient(135deg,#d8e9fa,#e7eaf4 55%,#cddff0)}
body[data-wall="warm"]{background:linear-gradient(135deg,#f4e4d9,#f4eee8 55%,#e9d8ce)}
body[data-wall="dark"]{background:radial-gradient(ellipse at 50% 0,#35445c,#1c2635 70%);color:#f4f6fa;--muted:#c0c7d1;--line:#ffffff24;--panel:#263244eF}
.topbar{max-width:1120px;margin:0 auto;display:flex;align-items:center;justify-content:space-between;height:42px}
.brand{display:flex;align-items:center;gap:10px;font-size:15px;font-weight:700;letter-spacing:.1px}
.brandmark{width:28px;height:28px;border-radius:9px;background:#fc3f1d;color:white;display:grid;place-items:center;font-size:19px;font-weight:700}
.actions{display:flex;align-items:center;gap:8px}
.iconbtn{border:1px solid var(--line);background:var(--panel);color:inherit;border-radius:12px;width:38px;height:38px;cursor:pointer;font-size:17px}
main{max-width:900px;margin:clamp(54px,10vh,105px) auto 0;text-align:center}
.clock{font-size:48px;font-weight:600;letter-spacing:-2px;font-variant-numeric:tabular-nums}
.date{font-size:15px;color:var(--muted);margin-top:5px;text-transform:capitalize}
.searchwrap{max-width:760px;margin:30px auto 0}
.search{height:60px;display:flex;align-items:center;background:var(--panel);border:1px solid var(--line);border-radius:19px;padding:6px 7px 6px 19px;box-shadow:0 10px 32px #29394b12}
.searchicon{font-size:20px;color:var(--muted);margin-right:12px}
input{flex:1;min-width:0;border:0;outline:0;background:transparent;color:inherit;font-size:17px}
input::placeholder{color:#89919c}
.submit{height:46px;border:0;border-radius:14px;background:var(--accent);color:white;padding:0 25px;font-size:15px;font-weight:600;cursor:pointer}
.tiles{display:flex;justify-content:center;gap:17px;flex-wrap:wrap;margin:38px auto 0;max-width:720px}
.tile{width:94px;color:inherit;text-decoration:none;font-size:13px;display:flex;flex-direction:column;align-items:center;gap:9px}
.tileicon{width:58px;height:58px;border-radius:19px;background:var(--panel);border:1px solid var(--line);display:grid;place-items:center;font-size:23px;box-shadow:0 5px 17px #29394b0c}
.tile:hover .tileicon{transform:translateY(-2px);box-shadow:0 8px 22px #29394b18}
.tileicon{transition:transform .15s,box-shadow .15s}
.section{max-width:760px;margin:48px auto 0;text-align:left}
.sectionhead{font-size:14px;font-weight:600;color:var(--muted);margin:0 0 12px 4px}
.info{background:var(--panel);border:1px solid var(--line);border-radius:16px;padding:17px 19px;color:var(--muted);font-size:13px;line-height:1.5}
.panel{display:none;position:fixed;right:34px;top:74px;width:245px;padding:16px;background:var(--panel);border:1px solid var(--line);border-radius:16px;box-shadow:0 12px 36px #18283b25;text-align:left;z-index:5}
.panel.open{display:block}.panel strong{font-size:14px}.panel label{display:block;font-size:13px;margin-top:14px;color:var(--muted)}
select{width:100%;margin-top:7px;padding:9px;border:1px solid var(--line);border-radius:9px;background:transparent;color:inherit}
@media(max-width:600px){body{padding:16px}.clock{font-size:40px}.search{height:56px}.submit{padding:0 16px}.tiles{gap:10px}.tile{width:78px}.tileicon{width:52px;height:52px}.panel{right:16px}}
</style></head>
<body>
<header class="topbar"><div class="brand"><span class="brandmark">Я</span><span>YandexRust</span></div>
<div class="actions"><button class="iconbtn" id="settings" aria-label="Настроить страницу" title="Настроить страницу">⚙</button></div></header>
<main>
<div class="clock" id="clock">--:--</div><div class="date" id="date"></div>
<div class="searchwrap"><form class="search" id="search"><span class="searchicon">⌕</span><input id="q" autocomplete="off" placeholder="Найдите что угодно или введите адрес"><button class="submit">Найти</button></form></div>
<nav class="tiles" aria-label="Быстрые ссылки">
<a class="tile" href="https://ya.ru"><span class="tileicon" style="color:#fc3f1d;font-weight:700">Я</span><span>Яндекс</span></a>
<a class="tile" href="https://mail.yandex.ru"><span class="tileicon">✉</span><span>Почта</span></a>
<a class="tile" href="https://yandex.ru/video"><span class="tileicon">▶</span><span>Видео</span></a>
<a class="tile" href="https://yandex.ru/maps"><span class="tileicon">⌖</span><span>Карты</span></a>
<a class="tile" href="https://music.yandex.ru"><span class="tileicon">♫</span><span>Музыка</span></a>
<a class="tile" href="https://translate.yandex.ru"><span class="tileicon">文</span><span>Переводчик</span></a>
</nav>
<section class="section"><div class="sectionhead">Быстрый доступ</div><div class="info">Открывайте нужные сайты через Табло или используйте умную строку для поиска. Эта страница встроена в браузер и не загружает внешний сайт при запуске.</div></section>
</main>
<aside class="panel" id="panel"><strong>Настроить новую вкладку</strong><label for="wall">Фон страницы</label><select id="wall"><option value="default">Светлый</option><option value="blue">Голубой</option><option value="warm">Тёплый</option><option value="dark">Тёмный</option></select></aside>
<script>
const clock=document.getElementById('clock'),date=document.getElementById('date');
function tick(){const n=new Date();clock.textContent=n.toLocaleTimeString('ru-RU',{hour:'2-digit',minute:'2-digit'});date.textContent=n.toLocaleDateString('ru-RU',{weekday:'long',day:'numeric',month:'long'});}
tick();setInterval(tick,15000);
document.getElementById('search').addEventListener('submit',function(e){e.preventDefault();const q=document.getElementById('q').value.trim();if(!q)return;const isUrl=/^(https?:\/\/|localhost|[\w-]+\.[a-z]{2,})/i.test(q);const target=isUrl?(q.includes('://')?q:'https://'+q):'https://yandex.ru/search/?text='+encodeURIComponent(q);location.href=target;});
const panel=document.getElementById('panel'),wall=document.getElementById('wall');
document.getElementById('settings').addEventListener('click',()=>panel.classList.toggle('open'));
wall.addEventListener('change',()=>{document.body.dataset.wall=wall.value==='default'?'':wall.value;try{localStorage.setItem('yr-wall',wall.value)}catch(_){}});
try{const saved=localStorage.getItem('yr-wall');if(saved){wall.value=saved;document.body.dataset.wall=saved==='default'?'':saved}}catch(_){}
document.addEventListener('click',e=>{if(!panel.contains(e.target)&&e.target.id!=='settings')panel.classList.remove('open')});
</script></body></html>"#;

fn home_url() -> Result<Url, url::ParseError> {
    let encoded = percent_encode(HOME_HTML.as_bytes());
    Url::parse(&format!("data:text/html;charset=utf-8,{encoded}"))
}

fn percent_encode(bytes: &[u8]) -> String {
    let mut result = String::with_capacity(bytes.len() * 3);
    for &byte in bytes {
        // Keep only RFC 3986 unreserved bytes. Reserved URL characters such as
        // '?' and '#' must be escaped inside a data: URL or they can terminate
        // the payload and turn the remainder into query/fragment data.
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            result.push(byte as char);
        } else {
            result.push_str(&format!("%{byte:02X}"));
        }
    }
    result
}

fn main() -> Result<(), Box<dyn Error>> {
    std::panic::set_hook(Box::new(|info| {
        let details = format!("{info}\n\nBacktrace:\n{}", Backtrace::force_capture());
        report_startup_error("Критическая ошибка Servo", &details);
    }));
    log_line("=== Servo test process started ===");
    log_line(&format!("Arguments: {:?}", std::env::args().collect::<Vec<_>>()));

    if rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .is_err()
    {
        report_startup_error(
            "Ошибка криптографического модуля",
            "Не удалось инициализировать TLS-провайдер Rustls.",
        );
        return Err(std::io::Error::other("Rustls provider initialization failed").into());
    }
    log_line("Rustls crypto provider initialized");

    let event_loop = match EventLoop::with_user_event().build() {
        Ok(event_loop) => event_loop,
        Err(error) => {
            report_startup_error("Ошибка Windows", &format!("Не удалось создать цикл событий: {error}"));
            return Err(Box::new(error));
        }
    };
    log_line("Winit event loop created");
    let mut app = App::new(&event_loop);
    let result = event_loop.run_app(&mut app);
    match result {
        Ok(()) => {
            log_line("Event loop ended normally");
            Ok(())
        }
        Err(error) => {
            report_startup_error("Ошибка цикла событий", &error.to_string());
            Err(Box::new(error))
        }
    }
}

struct AppState {
    window: Window,
    servo: Servo,
    rendering_context: Rc<WindowRenderingContext>,
    webviews: RefCell<Vec<WebView>>,
    first_frame_logged: Cell<bool>,
    cursor_position: Cell<DevicePoint>,
    modifiers: Cell<Modifiers>,
}

impl servo::WebViewDelegate for AppState {
    fn notify_new_frame_ready(&self, _: WebView) {
        self.window.request_redraw();
    }
}

enum App {
    Initial(Waker),
    Running(Rc<AppState>),
    Failed,
}

impl App {
    fn new(event_loop: &EventLoop<WakerEvent>) -> Self {
        Self::Initial(Waker::new(event_loop))
    }
}

impl ApplicationHandler<WakerEvent> for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        if let Self::Initial(waker) = self {
            log_line("Winit resumed callback entered");
            let display = match event_loop.display_handle() {
                Ok(display) => display,
                Err(error) => {
                    report_startup_error("Ошибка дисплея", &format!("Не удалось получить display handle: {error}"));
                    *self = Self::Failed;
                    event_loop.exit();
                    return;
                }
            };
            let window = match event_loop.create_window(
                Window::default_attributes().with_title("YandexRust Privacy"),
            ) {
                Ok(window) => window,
                Err(error) => {
                    report_startup_error("Ошибка окна", &format!("Не удалось создать окно приложения: {error}"));
                    *self = Self::Failed;
                    event_loop.exit();
                    return;
                }
            };
            let handle = match window.window_handle() {
                Ok(handle) => handle,
                Err(error) => {
                    report_startup_error("Ошибка окна", &format!("Не удалось получить оконный дескриптор: {error}"));
                    *self = Self::Failed;
                    event_loop.exit();
                    return;
                }
            };
            let context = match WindowRenderingContext::new(display, handle, window.inner_size()) {
                Ok(context) => Rc::new(context),
                Err(error) => {
                    report_startup_error(
                        "Ошибка графики",
                        &format!("Servo не смог создать графический OpenGL-контекст: {error:?}. Это может быть связано с видеодрайвером или неподдерживаемой версией OpenGL."),
                    );
                    *self = Self::Failed;
                    event_loop.exit();
                    return;
                }
            };
            log_line("OpenGL rendering context created");
            if let Err(error) = context.make_current() {
                report_startup_error(
                    "Видеодрайвер не поддерживает запуск Servo",
                    &format!("Не удалось активировать OpenGL-контекст: {error:?}. Вероятно, видеодрайвер не предоставляет необходимую функцию или версию OpenGL."),
                );
                *self = Self::Failed;
                event_loop.exit();
                return;
            }
            log_line("OpenGL context made current successfully");

            log_line("Creating Servo engine");
            let servo = ServoBuilder::default()
                .event_loop_waker(Box::new(waker.clone()))
                .build();
            servo.setup_logging();
            log_line("Servo engine initialized");

            let state = Rc::new(AppState {
                window,
                servo,
                rendering_context: context,
                webviews: RefCell::new(Vec::new()),
                first_frame_logged: Cell::new(false),
                cursor_position: Cell::new(DevicePoint::default()),
                modifiers: Cell::new(Modifiers::default()),
            });

            // Browser startup is the local new-tab page. A URL is opened only when
            // explicitly supplied for development/testing.
            let initial_url = match std::env::args().nth(1) {
                Some(value) => Url::parse(&value),
                None => home_url(),
            };
            match initial_url {
                Ok(url) => {
                    log_line(&format!("Creating initial WebView: {url}"));
                    let view = WebViewBuilder::new(&state.servo, state.rendering_context.clone())
                        .url(url)
                        .hidpi_scale_factor(Scale::new(state.window.scale_factor() as f32))
                        .delegate(state.clone())
                        .build();
                    state.webviews.borrow_mut().push(view);
                    log_line("Initial WebView created successfully");
                    *self = Self::Running(state);
                }
                Err(error) => {
                    report_startup_error("Ошибка стартовой страницы", &format!("Некорректный адрес: {error}"));
                    *self = Self::Failed;
                    event_loop.exit();
                }
            }
        }
    }

    fn user_event(&mut self, _: &winit::event_loop::ActiveEventLoop, _: WakerEvent) {
        if let Self::Running(state) = self {
            state.servo.spin_event_loop();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _: winit::window::WindowId,
        event: WindowEvent,
    ) {
        if let Self::Running(state) = self {
            state.servo.spin_event_loop();
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                if let Self::Running(state) = self {
                    if let Some(view) = state.webviews.borrow().last() {
                        if !state.first_frame_logged.get() {
                            log_line("First redraw: entering WebView::paint");
                            view.paint();
                            log_line("First WebView::paint completed; presenting frame");
                            state.rendering_context.present();
                            log_line("First frame presented successfully");
                            state.first_frame_logged.set(true);
                        } else {
                            view.paint();
                            state.rendering_context.present();
                        }
                    }
                }
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                if let Self::Running(state) = self {
                    let source = modifiers.state();
                    let mut flags = Modifiers::default();
                    if source.shift_key() { flags.insert(Modifiers::SHIFT); }
                    if source.control_key() { flags.insert(Modifiers::CONTROL); }
                    if source.alt_key() { flags.insert(Modifiers::ALT); }
                    if source.super_key() { flags.insert(Modifiers::META); }
                    state.modifiers.set(flags);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Self::Running(state) = self {
                    let point = DevicePoint::new(position.x as f32, position.y as f32);
                    state.cursor_position.set(point);
                    if let Some(view) = state.webviews.borrow().last() {
                        view.notify_input_event(InputEvent::MouseMove(ServoMouseMoveEvent::new(point.into())));
                        state.servo.spin_event_loop();
                    }
                }
            }
            WindowEvent::MouseInput { state: button_state, button, .. } => {
                if let Self::Running(state) = self {
                    let servo_button = match button {
                        WinitMouseButton::Left => ServoMouseButton::Primary,
                        WinitMouseButton::Middle => ServoMouseButton::Auxiliary,
                        WinitMouseButton::Right => ServoMouseButton::Secondary,
                        WinitMouseButton::Back => ServoMouseButton::Back,
                        WinitMouseButton::Forward => ServoMouseButton::Forward,
                        WinitMouseButton::Other(value) => ServoMouseButton::Other(value),
                    };
                    let action = if button_state == ElementState::Pressed {
                        ServoMouseButtonAction::Down
                    } else {
                        ServoMouseButtonAction::Up
                    };
                    if let Some(view) = state.webviews.borrow().last() {
                        view.notify_input_event(InputEvent::MouseButton(ServoMouseButtonEvent::new(
                            action,
                            servo_button,
                            state.cursor_position.get().into(),
                        )));
                        state.servo.spin_event_loop();
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let Self::Running(state) = self {
                    let key = match &event.logical_key {
                        WinitKey::Character(character) => ServoKey::Character(character.to_string()),
                        WinitKey::Named(named) => ServoKey::from_str(&format!("{named:?}")).unwrap_or_default(),
                        WinitKey::Unidentified(_) | WinitKey::Dead(_) => ServoKey::default(),
                    };
                    let code = match event.physical_key {
                        PhysicalKey::Code(code) => ServoCode::from_str(&format!("{code:?}"))
                            .unwrap_or(ServoCode::Unidentified),
                        PhysicalKey::Unidentified(_) => ServoCode::Unidentified,
                    };
                    let location = match event.location {
                        WinitKeyLocation::Left => ServoKeyLocation::Left,
                        WinitKeyLocation::Right => ServoKeyLocation::Right,
                        WinitKeyLocation::Numpad => ServoKeyLocation::Numpad,
                        _ => ServoKeyLocation::Standard,
                    };
                    let key_state = if event.state == ElementState::Pressed {
                        KeyState::Down
                    } else {
                        KeyState::Up
                    };
                    let input = ServoKeyboardEvent::new_without_event(
                        key_state,
                        key,
                        code,
                        location,
                        state.modifiers.get(),
                        event.repeat,
                        false,
                    );
                    if let Some(view) = state.webviews.borrow().last() {
                        view.notify_input_event(InputEvent::Keyboard(input));
                        state.servo.spin_event_loop();
                    }
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if let Self::Running(state) = self {
                    if let Some(view) = state.webviews.borrow().last() {
                        let (x, y, mode) = match delta {
                            MouseScrollDelta::LineDelta(x, y) =>
                                ((x * 76.0) as f64, (y * 76.0) as f64, WheelMode::DeltaLine),
                            MouseScrollDelta::PixelDelta(p) =>
                                (p.x, p.y, WheelMode::DeltaPixel),
                        };
                        view.notify_input_event(InputEvent::Wheel(WheelEvent::new(
                            WheelDelta { x, y, z: 0.0, mode },
                            state.cursor_position.get().into(),
                            state.modifiers.get(),
                        )));
                        state.servo.spin_event_loop();
                    }
                }
            }
            WindowEvent::Resized(size) => {
                if let Self::Running(state) = self {
                    if let Some(view) = state.webviews.borrow().last() {
                        view.resize(size);
                    }
                }
            }
            _ => {}
        }
    }
}

#[derive(Clone)]
struct Waker(winit::event_loop::EventLoopProxy<WakerEvent>);

#[derive(Debug)]
struct WakerEvent;

impl Waker {
    fn new(event_loop: &EventLoop<WakerEvent>) -> Self {
        Self(event_loop.create_proxy())
    }
}

impl embedder_traits::EventLoopWaker for Waker {
    fn clone_box(&self) -> Box<dyn embedder_traits::EventLoopWaker> {
        Box::new(Self(self.0.clone()))
    }

    fn wake(&self) {
        if let Err(error) = self.0.send_event(WakerEvent) {
            warn!(?error, "Could not wake winit event loop");
        }
    }
}
