// Servo engine integration probe. Based on Servo's official winit_minimal example.
// MPL-2.0; upstream: https://github.com/servo/servo/blob/main/components/servo/examples/winit_minimal.rs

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

use euclid::Scale;
use servo::{
    InputEvent, Modifiers, Servo, ServoBuilder, WebView, WebViewBuilder,
    WheelDelta, WheelEvent, WheelMode, RenderingContext, WindowRenderingContext,
};
use tracing::warn;
use url::Url;
use webrender_api::units::DevicePoint;
use winit::{
    application::ApplicationHandler,
    event::{MouseScrollDelta, WindowEvent},
    event_loop::EventLoop,
    raw_window_handle::{HasDisplayHandle, HasWindowHandle},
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
<title>Новая вкладка</title>
<style>
*{box-sizing:border-box}html,body{margin:0;min-height:100%;font-family:Arial, sans-serif;color:#202124}
body{min-height:100vh;background:linear-gradient(135deg,#dce8f8 0%,#e9e9f2 45%,#dce4ef 100%);padding:7vh 7vw}
.top{display:flex;justify-content:flex-end;gap:12px;color:#4b5563;font-size:14px}
main{max-width:850px;margin:12vh auto 0;text-align:center}
.logo{font-size:58px;font-weight:700;letter-spacing:-3px;color:#fc3f1d;margin-bottom:32px}
.search{display:flex;background:#fff;border-radius:18px;padding:8px;box-shadow:0 8px 30px #24364b20}
input{flex:1;min-width:0;border:0;outline:0;padding:16px 18px;font-size:18px;background:transparent}
button{border:0;border-radius:13px;background:#fc3f1d;color:white;padding:0 26px;font-size:16px;cursor:pointer}
.tiles{display:flex;justify-content:center;gap:22px;flex-wrap:wrap;margin:44px auto}
.tile{width:105px;color:#303846;text-decoration:none;font-size:14px}
.circle{width:58px;height:58px;border-radius:19px;background:#ffffffc9;margin:0 auto 10px;display:grid;place-items:center;font-size:24px;box-shadow:0 4px 16px #24364b12}
.hint{color:#697586;font-size:14px;margin-top:30px}
@media(max-width:600px){body{padding:24px}main{margin-top:15vh}.logo{font-size:44px}}
</style></head><body><div class="top"><span>Новая вкладка</span></div>
<main><div class="logo">Я</div><form class="search" id="search"><input id="q" autofocus placeholder="Найдите что угодно или введите адрес"><button>Найти</button></form>
<div class="tiles">
<a class="tile" href="https://ya.ru"><div class="circle">Я</div>Яндекс</a>
<a class="tile" href="https://mail.yandex.ru"><div class="circle">✉</div>Почта</a>
<a class="tile" href="https://yandex.ru/video"><div class="circle">▶</div>Видео</a>
<a class="tile" href="https://yandex.ru/maps"><div class="circle">⌖</div>Карты</a>
<a class="tile" href="https://music.yandex.ru"><div class="circle">♫</div>Музыка</a>
</div><div class="hint">Введите запрос или адрес сайта, чтобы перейти на страницу</div></main>
<script>
document.getElementById('search').addEventListener('submit',function(e){e.preventDefault();let q=document.getElementById('q').value.trim();if(!q)return;let u=/^(https?:\/\/|localhost|[\w-]+\.[a-z]{2,})/i.test(q)?(q.includes('://')?q:'https://'+q):'https://yandex.ru/search/?text='+encodeURIComponent(q);location.href=u;});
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
                            DevicePoint::default().into(),
                            Modifiers::default(),
                        )));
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
