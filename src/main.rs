#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;

struct BrowserPrototype {
    address: String,
    status: String,
    dark_mode: bool,
}

impl Default for BrowserPrototype {
    fn default() -> Self {
        Self {
            address: String::new(),
            status: "Готов к работе. Введите адрес сайта или поисковый запрос.".into(),
            dark_mode: false,
        }
    }
}

impl BrowserPrototype {
    fn navigate(&mut self) {
        let input = self.address.trim();
        if input.is_empty() {
            self.status = "Сначала введите адрес или поисковый запрос.".into();
            return;
        }

        let url = if input.starts_with("https://") || input.starts_with("http://") {
            input.to_owned()
        } else if input.contains('.') && !input.contains(' ') {
            format!("https://{input}")
        } else {
            format!("https://yandex.ru/search/?text={}", urlencoding::encode(input))
        };

        match webbrowser::open(&url) {
            Ok(_) => self.status = "Ссылка передана внешнему браузеру Windows. Встроенный веб-движок ещё не подключён.".into(),
            Err(err) => self.status = format!("Не удалось открыть ссылку: {err}"),
        }
    }

    fn open_url(&mut self, url: &str) {
        self.address = url.to_owned();
        self.navigate();
    }
}

impl eframe::App for BrowserPrototype {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(if self.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        });

        egui::TopBottomPanel::top("browser_toolbar").show(ctx, |ui| {
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                ui.heading("ЯRust");
                ui.label(egui::RichText::new("PRIVACY").small().weak());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Новая вкладка").clicked() {
                        self.address.clear();
                        self.status = "Новая стартовая страница.".into();
                    }
                });
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let width = (ui.available_width() - 82.0).max(140.0);
                let response = ui.add_sized(
                    [width, 38.0],
                    egui::TextEdit::singleline(&mut self.address)
                        .hint_text("Введите адрес сайта или запрос в Яндексе"),
                );
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.navigate();
                }
                if ui.add_sized([74.0, 38.0], egui::Button::new("Перейти")).clicked() {
                    self.navigate();
                }
            });
            ui.add_space(5.0);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(34.0);
                ui.heading(egui::RichText::new("Добро пожаловать").size(28.0));
                ui.label("Лёгкая независимая браузерная оболочка на Rust");
                ui.add_space(22.0);

                ui.group(|ui| {
                    ui.set_min_width(420.0);
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new("Быстрый доступ").strong());
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            for (label, url) in [
                                ("Яндекс", "https://ya.ru"),
                                ("Почта", "https://mail.yandex.ru"),
                                ("Карты", "https://yandex.ru/maps"),
                                ("Wikipedia", "https://ru.wikipedia.org"),
                                ("GitHub", "https://github.com"),
                            ] {
                                if ui.add_sized([112.0, 42.0], egui::Button::new(label)).clicked() {
                                    self.open_url(url);
                                }
                            }
                        });
                    });
                });
            });

            ui.add_space(26.0);
            ui.separator();
            ui.horizontal(|ui| {
                ui.heading("Настройки");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.checkbox(&mut self.dark_mode, "Тёмная тема");
                });
            });
            ui.label("Приватность: прототип не отправляет историю разработчику и не содержит встроенной телеметрии.");
            ui.label("Защита от трекеров: пока не подключена; переключатель не показываем, чтобы не создавать ложное впечатление.");
            ui.add_space(12.0);
            ui.label(egui::RichText::new(&self.status).color(ui.visuals().strong_text_color()));
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(
                    "Важно: сейчас сайты открываются во внешнем браузере Windows. Для полноценной работы внутри окна требуется отдельный веб-движок.",
                )
                .small()
                .weak(),
            );
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ЯRust Privacy")
            .with_inner_size([860.0, 580.0])
            .with_min_inner_size([620.0, 420.0]),
        ..Default::default()
    };

    eframe::run_native(
        "ЯRust Privacy",
        options,
        Box::new(|_cc| Ok(Box::<BrowserPrototype>::default())),
    )
}
