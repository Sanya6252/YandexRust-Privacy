use eframe::egui;

struct BrowserPrototype {
    address: String,
    status: String,
    dark_mode: bool,
    tracker_blocking: bool,
}

impl Default for BrowserPrototype {
    fn default() -> Self {
        Self {
            address: String::new(),
            status: "Приватность: прототип не отправляет историю разработчику.".into(),
            dark_mode: false,
            tracker_blocking: true,
        }
    }
}

impl BrowserPrototype {
    fn navigate(&mut self) {
        let input = self.address.trim();
        if input.is_empty() { return; }
        let url = if input.contains(' ') || (!input.contains('.') && !input.starts_with("http")) {
            format!("https://yandex.ru/search/?text={}", input.replace(' ', "+"))
        } else if input.starts_with("http://") || input.starts_with("https://") {
            input.to_owned()
        } else {
            format!("https://{input}")
        };
        match webbrowser::open(&url) {
            Ok(_) => self.status = "Открыто во внешнем браузере Windows. Встроенный движок ещё не подключён.".into(),
            Err(err) => self.status = format!("Не удалось открыть ссылку: {err}"),
        }
    }
}

impl eframe::App for BrowserPrototype {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(if self.dark_mode { egui::Visuals::dark() } else { egui::Visuals::light() });
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("ЯRust");
                ui.label("Privacy");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Новая вкладка").clicked() { self.address.clear(); }
                });
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 76.0).max(120.0);
                let response = ui.add_sized([w, 38.0], egui::TextEdit::singleline(&mut self.address).hint_text("Адрес или поисковый запрос"));
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { self.navigate(); }
                if ui.add_sized([68.0, 38.0], egui::Button::new("Перейти")).clicked() { self.navigate(); }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(38.0);
                ui.heading("Добро пожаловать");
                ui.label("Лёгкая оболочка браузера на Rust");
                ui.add_space(20.0);
                ui.horizontal_wrapped(|ui| {
                    for (label, url) in [("Яндекс", "https://ya.ru"), ("Wikipedia", "https://ru.wikipedia.org"), ("GitHub", "https://github.com")] {
                        if ui.add_sized([130.0, 54.0], egui::Button::new(label)).clicked() {
                            self.address = url.into(); self.navigate();
                        }
                    }
                });
            });
            ui.add_space(34.0);
            ui.separator();
            ui.heading("Приватность и производительность");
            ui.checkbox(&mut self.tracker_blocking, "Блокировка трекеров (элемент интерфейса; фильтр ещё не подключён)");
            ui.checkbox(&mut self.dark_mode, "Тёмная тема");
            ui.label("Без скрытой телеметрии в этом прототипе. Минимум фоновых задач.");
            ui.add_space(10.0);
            ui.label(&self.status);
            ui.add_space(12.0);
            ui.label(egui::RichText::new("Важно: это ранний прототип. Сайты пока открываются во внешнем браузере, а не внутри окна.").small());
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("ЯRust Privacy").with_inner_size([900.0, 620.0]).with_min_inner_size([640.0, 440.0]),
        ..Default::default()
    };
    eframe::run_native("ЯRust Privacy", options, Box::new(|_cc| Ok(Box::<BrowserPrototype>::default())))
}
