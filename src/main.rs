#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use fltk::{
    app,
    button::Button,
    enums::{Align, Color, FrameType},
    frame::Frame,
    group::{Pack, PackType},
    input::Input,
    prelude::*,
    window::Window,
};
use std::{cell::RefCell, rc::Rc};

fn make_url(text: &str) -> Option<String> {
    let value = text.trim();
    if value.is_empty() { return None; }
    Some(if value.starts_with("https://") || value.starts_with("http://") {
        value.to_owned()
    } else if value.contains('.') && !value.contains(char::is_whitespace) {
        format!("https://{value}")
    } else {
        format!("https://yandex.ru/search/?text={}", urlencoding::encode(value))
    })
}

fn main() {
    // FLTK uses native Windows drawing and does not require OpenGL.
    let app = app::App::default();
    app::set_scheme(app::Scheme::Gtk);
    app::set_visual(app::Visual::None);

    let mut win = Window::new(100, 100, 980, 680, "ЯRust — лёгкий браузер");
    win.set_color(Color::from_rgb(246, 247, 249));

    let mut root = Pack::new(18, 18, 944, 644, "");
    root.set_type(PackType::Vertical);
    root.set_spacing(12);

    let mut header = Frame::new(0, 0, 944, 54, "ЯRust");
    header.set_label_size(30);
    header.set_label_color(Color::from_rgb(40, 45, 55));
    header.set_align(Align::Left | Align::Inside);

    let mut subtitle = Frame::new(0, 0, 944, 28, "Лёгкая браузерная оболочка для Windows");
    subtitle.set_label_size(15);
    subtitle.set_label_color(Color::from_rgb(100, 106, 116));
    subtitle.set_align(Align::Left | Align::Inside);

    let mut address = Input::new(0, 0, 944, 42, "");
    address.set_text_size(16);
    address.set_value("");
    address.set_tooltip("Введите адрес сайта или поисковый запрос");

    let mut actions = Pack::new(0, 0, 944, 42, "");
    actions.set_type(PackType::Horizontal);
    actions.set_spacing(8);
    let mut go = Button::new(0, 0, 130, 40, "Перейти");
    let mut yandex = Button::new(0, 0, 130, 40, "Яндекс");
    let mut mail = Button::new(0, 0, 130, 40, "Почта");
    let mut maps = Button::new(0, 0, 130, 40, "Карты");
    let mut video = Button::new(0, 0, 130, 40, "Видео");
    actions.end();

    let mut status = Frame::new(0, 0, 944, 44, "Готов к работе. Введите адрес или запрос.");
    status.set_label_size(14);
    status.set_label_color(Color::from_rgb(75, 82, 94));
    status.set_align(Align::Left | Align::Inside);

    let mut section = Frame::new(0, 0, 944, 32, "Быстрый доступ");
    section.set_label_size(18);
    section.set_label_color(Color::from_rgb(45, 50, 60));
    section.set_align(Align::Left | Align::Inside);

    let mut note = Frame::new(0, 0, 944, 72,
        "Важно: пока это облегчённая оболочка. Сайты открываются во внешнем браузере Windows.\nВстроенный веб-движок ещё не подключён.");
    note.set_label_size(13);
    note.set_label_color(Color::from_rgb(115, 120, 130));
    note.set_align(Align::Left | Align::Inside);

    root.end();
    win.end();
    win.make_resizable(true);
    win.show();

    let status_ref = Rc::new(RefCell::new(status));
    let address_ref = Rc::new(RefCell::new(address));

    {
        let s = status_ref.clone();
        let a = address_ref.clone();
        go.set_callback(move |_| {
            let input = a.borrow().value();
            match make_url(&input) {
                Some(url) => match webbrowser::open(&url) {
                    Ok(_) => s.borrow_mut().set_label("Ссылка открыта во внешнем браузере."),
                    Err(e) => s.borrow_mut().set_label(&format!("Не удалось открыть ссылку: {e}")),
                },
                None => s.borrow_mut().set_label("Сначала введите адрес сайта или запрос."),
            }
        });
    }

    for (button, url, label) in [
        (&mut yandex, "https://ya.ru", "Открыт Яндекс."),
        (&mut mail, "https://mail.yandex.ru", "Открыта Почта."),
        (&mut maps, "https://yandex.ru/maps", "Открыты Карты."),
        (&mut video, "https://yandex.ru/video", "Открыто Видео."),
    ] {
        let s = status_ref.clone();
        let target = url.to_owned();
        let message = label.to_owned();
        button.set_callback(move |_| {
            match webbrowser::open(&target) {
                Ok(_) => s.borrow_mut().set_label(&message),
                Err(e) => s.borrow_mut().set_label(&format!("Не удалось открыть ссылку: {e}")),
            }
        });
    }

    // Enter in the address field performs the same navigation as the button.
    {
        let s = status_ref.clone();
        let a = address_ref.clone();
        address_ref.borrow_mut().set_trigger(fltk::enums::CallbackTrigger::EnterKey);
        address_ref.borrow_mut().set_callback(move |_| {
            let input = a.borrow().value();
            match make_url(&input) {
                Some(url) => match webbrowser::open(&url) {
                    Ok(_) => s.borrow_mut().set_label("Ссылка открыта во внешнем браузере."),
                    Err(e) => s.borrow_mut().set_label(&format!("Не удалось открыть ссылку: {e}")),
                },
                None => s.borrow_mut().set_label("Сначала введите адрес сайта или запрос."),
            }
        });
    }

    let _ = (header, subtitle, section, note);
    if let Err(error) = app.run() {
        eprintln!("Ошибка графического интерфейса: {error}");
    }
}
