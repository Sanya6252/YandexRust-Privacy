// Servo engine integration probe. Based on Servo's official winit_minimal example.
// MPL-2.0; upstream: https://github.com/servo/servo/blob/main/components/servo/examples/winit_minimal.rs

use std::{cell::RefCell, error::Error, rc::Rc};

use euclid::Scale;
use servo::{
    InputEvent, Modifiers, Servo, ServoBuilder, WebView, WebViewBuilder,
    WheelDelta, WheelEvent, WheelMode, WindowRenderingContext,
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
                .create_window(Window::default_attributes().with_title("Servo engine probe"))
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

            let initial_url = std::env::args()
                .nth(1)
                .unwrap_or_else(|| "https://example.com/".to_owned());
            match Url::parse(&initial_url) {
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
                    eprintln!("Invalid URL: {error}");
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

impl servo_embedder_traits::EventLoopWaker for Waker {
    fn clone_box(&self) -> Box<dyn servo_embedder_traits::EventLoopWaker> {
        Box::new(Self(self.0.clone()))
    }

    fn wake(&self) {
        if let Err(error) = self.0.send_event(WakerEvent) {
            warn!(?error, "Could not wake winit event loop");
        }
    }
}
