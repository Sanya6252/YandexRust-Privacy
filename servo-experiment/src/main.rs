// Servo engine integration probe. Based on Servo's official winit_minimal example.
// MPL-2.0; upstream: https://github.com/servo/servo/blob/main/components/servo/examples/winit_minimal.rs

use std::{cell::RefCell, error::Error, rc::Rc};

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
        if byte.is_ascii_alphanumeric() || b"-_.!~*'();,/?@&=+$".contains(&byte) {
            result.push(byte as char);
        } else {
            result.push_str(&format!("%{byte:02X}"));
        }
    }
    result
}

fn main() -> Result<(), Box<dyn Error>> {
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .expect("Failed to install Rustls crypto provider");

    let event_loop = EventLoop::with_user_event().build()?;
    let mut app = App::new(&event_loop);
    event_loop.run_app(&mut app)?;
    Ok(())
}

struct AppState {
    window: Window,
    servo: Servo,
    rendering_context: Rc<WindowRenderingContext>,
    webviews: RefCell<Vec<WebView>>,
}

impl servo::WebViewDelegate for AppState {
    fn notify_new_frame_ready(&self, _: WebView) {
        self.window.request_redraw();
    }
}

enum App {
    Initial(Waker),
    Running(Rc<AppState>),
}

impl App {
    fn new(event_loop: &EventLoop<WakerEvent>) -> Self {
        Self::Initial(Waker::new(event_loop))
    }
}

impl ApplicationHandler<WakerEvent> for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        if let Self::Initial(waker) = self {
            let display = event_loop.display_handle().expect("display handle");
            let window = event_loop
                .create_window(Window::default_attributes().with_title("YandexRust Privacy"))
                .expect("window");
            let handle = window.window_handle().expect("window handle");
            let context = Rc::new(
                WindowRenderingContext::new(display, handle, window.inner_size())
                    .expect("Servo rendering context"),
            );
            let _ = context.make_current();

            let servo = ServoBuilder::default()
                .event_loop_waker(Box::new(waker.clone()))
                .build();
            servo.setup_logging();

            let state = Rc::new(AppState {
                window,
                servo,
                rendering_context: context,
                webviews: RefCell::new(Vec::new()),
            });

            // Browser startup is the local new-tab page. A URL is opened only when
            // explicitly supplied for development/testing.
            let initial_url = match std::env::args().nth(1) {
                Some(value) => Url::parse(&value),
                None => home_url(),
            };
            match initial_url {
                Ok(url) => {
                    let view = WebViewBuilder::new(&state.servo, state.rendering_context.clone())
                        .url(url)
                        .hidpi_scale_factor(Scale::new(state.window.scale_factor() as f32))
                        .delegate(state.clone())
                        .build();
                    state.webviews.borrow_mut().push(view);
                    *self = Self::Running(state);
                }
                Err(error) => {
                    eprintln!("Invalid initial URL: {error}");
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
                        view.paint();
                        state.rendering_context.present();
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
