#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;

#[derive(Clone)]
struct Tab {
    title: String,
    address: String,
}

struct BrowserApp {
    address: String,
    tabs: Vec<Tab>,
    active_tab: usize,
    dark_mode: bool,
    show_settings: bool,
    show_bookmarks: bool,
    show_history: bool,
    status: String,
    history: Vec<String>,
}

impl Default for BrowserApp {
    fn default() -> Self {
        Self {
            address: String::new(),
            tabs: vec![Tab { title: "Новая вкладка".into(), address: String::new() }],
            active_tab: 0,
            dark_mode: false,
            show_settings: false,
            show_bookmarks: false,
            show_history: false,
            status: "Введите адрес сайта или поисковый запрос".into(),
            history: Vec::new(),
        }
    }
}

impl BrowserApp {
    fn navigate(&mut self) {
        let input = self.address.trim().to_owned();
        if input.is_empty() {
            self.status = "Введите адрес сайта или запрос".into();
            return;
        }

        let url = if input.starts_with("https://") || input.starts_with("http://") {
            input.clone()
        } else if input.contains('.') && !input.contains(' ') {
            format!("https://{input}")
        } else {
            format!("https://yandex.ru/search/?text={}", urlencoding::encode(&input))
        };

        self.history.push(url.clone());
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            tab.address = url.clone();
            tab.title = input;
        }

        match webbrowser::open(&url) {
            Ok(_) => self.status = "Ссылка открыта во внешнем браузере Windows. Встроенный движок пока не подключён.".into(),
            Err(err) => self.status = format!("Не удалось открыть ссылку: {err}"),
        }
    }

    fn open_link(&mut self, label: &str, url: &str) {
        self.address = url.to_owned();
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            tab.title = label.to_owned();
            tab.address = url.to_owned();
        }
        self.navigate();
    }

    fn new_tab(&mut self) {
        self.tabs.push(Tab { title: "Новая вкладка".into(), address: String::new() });
        self.active_tab = self.tabs.len() - 1;
        self.address.clear();
        self.status = "Открыта новая вкладка".into();
    }

    fn card(ui: &mut egui::Ui, icon: &str, title: &str, subtitle: &str) -> bool {
        ui.add_sized([145.0, 94.0], egui::Button::new(
            egui::RichText::new(format!("{icon}\n{title}\n")).size(15.0).strong()
        ).wrap()).on_hover_text(subtitle).clicked()
    }
}

impl eframe::App for BrowserApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(if self.dark_mode { egui::Visuals::dark() } else { egui::Visuals::light() });
        let accent = egui::Color32::from_rgb(255, 204, 0);
        let muted = if self.dark_mode { egui::Color32::from_gray(170) } else { egui::Color32::from_gray(105) };

        egui::TopBottomPanel::top("tabs").show(ctx, |ui| {
            ui.add_space(5.0);
            ui.horizontal_wrapped(|ui| {
                let mut close_index = None;
                for (i, tab) in self.tabs.iter().enumerate() {
                    let short_title: String = tab.title.chars().take(19).collect();
                    let text = if tab.title.chars().count() > 19 { format!("{short_title}…") } else { tab.title.clone() };
                    let response = ui.selectable_label(i == self.active_tab, format!("{}  {}", if i == self.active_tab { "●" } else { "○" }, text));
                    if response.clicked() {
                        self.active_tab = i;
                        self.address = self.tabs[i].address.clone();
                    }
                    if self.tabs.len() > 1 && response.secondary_clicked() { close_index = Some(i); }
                }
                if let Some(i) = close_index {
                    self.tabs.remove(i);
                    self.active_tab = self.active_tab.min(self.tabs.len().saturating_sub(1));
                    self.address = self.tabs[self.active_tab].address.clone();
                }
                if ui.button("＋").on_hover_text("Новая вкладка").clicked() { self.new_tab(); }
            });
            ui.add_space(4.0);
        });

        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("←").on_hover_text("Назад (пока недоступно)").clicked() { self.status = "История навигации внутри приложения появится после подключения движка".into(); }
                if ui.button("→").on_hover_text("Вперёд (пока недоступно)").clicked() { self.status = "Переход вперёд пока недоступен".into(); }
                if ui.button("↻").on_hover_text("Обновить").clicked() {
                    if !self.address.is_empty() { self.navigate(); }
                }
                let response = ui.add_sized(
                    [ui.available_width() - 90.0, 36.0],
                    egui::TextEdit::singleline(&mut self.address)
                        .hint_text("🔎  Поиск в Яндексе или адрес сайта")
                        .desired_width(f32::INFINITY),
                );
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { self.navigate(); }
                if ui.add_sized([76.0, 36.0], egui::Button::new("Перейти")).clicked() { self.navigate(); }
            });
            ui.add_space(5.0);
        });

        egui::TopBottomPanel::top("quickbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (name, url) in [
                    ("Яндекс", "https://ya.ru"),
                    ("Почта", "https://mail.yandex.ru"),
                    ("Карты", "https://yandex.ru/maps"),
                    ("Видео", "https://yandex.ru/video"),
                ] {
                    if ui.small_button(name).clicked() { self.open_link(name, url); }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("⚙ Настройки").clicked() { self.show_settings = !self.show_settings; }
                    if ui.small_button("☆ Закладки").clicked() { self.show_bookmarks = !self.show_bookmarks; self.show_history = false; }
                    if ui.small_button("◷ История").clicked() { self.show_history = !self.show_history; self.show_bookmarks = false; }
                });
            });
        });

        egui::SidePanel::left("sidebar").resizable(false).default_width(58.0).show(ctx, |ui| {
            ui.add_space(12.0);
            for (symbol, tip) in [("⌂", "Главная"), ("☆", "Закладки"), ("◷", "История"), ("↓", "Загрузки"), ("⚙", "Настройки")] {
                if ui.add_sized([38.0, 42.0], egui::Button::new(egui::RichText::new(symbol).size(20.0))).on_hover_text(tip).clicked() {
                    match symbol {
                        "☆" => { self.show_bookmarks = !self.show_bookmarks; self.show_history = false; }
                        "◷" => { self.show_history = !self.show_history; self.show_bookmarks = false; }
                        "⚙" => self.show_settings = !self.show_settings,
                        "↓" => self.status = "Скачивания появятся после подключения встроенного движка".into(),
                        _ => { self.show_bookmarks = false; self.show_history = false; self.show_settings = false; }
                    }
                }
                ui.add_space(5.0);
            }
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.show_settings {
                ui.heading("Настройки");
                ui.separator();
                ui.checkbox(&mut self.dark_mode, "Тёмная тема");
                ui.label("Приватность");
                ui.label("• История не отправляется разработчику.");
                ui.label("• Скрытая телеметрия в прототипе не используется.");
                ui.label("• Блокировка рекламы и трекеров ещё не реализована.");
                ui.add_space(10.0);
                ui.label("Производительность");
                ui.label("Лёгкий интерфейс без фоновых анимаций.");
            } else if self.show_bookmarks {
                ui.heading("Закладки");
                ui.separator();
                for (name, url) in [("Яндекс", "https://ya.ru"), ("Почта", "https://mail.yandex.ru"), ("Карты", "https://yandex.ru/maps"), ("Wikipedia", "https://ru.wikipedia.org")] {
                    if ui.button(format!("☆  {name}")).clicked() { self.open_link(name, url); }
                }
            } else if self.show_history {
                ui.heading("История");
                ui.separator();
                if self.history.is_empty() { ui.label("Здесь будут отображаться открытые адреса."); }
                let recent: Vec<String> = self.history.iter().rev().take(30).cloned().collect();
                for url in recent {
                    if ui.selectable_label(false, &url).clicked() { self.address = url; self.navigate(); }
                }
            } else {
                ui.vertical_centered(|ui| {
                    ui.add_space(26.0);
                    ui.label(egui::RichText::new("ЯRust").size(38.0).strong().color(accent));
                    ui.label(egui::RichText::new("Лёгкий браузерный интерфейс").size(17.0).color(muted));
                    ui.add_space(18.0);
                    let search = ui.add_sized([ui.available_width().min(560.0), 46.0],
                        egui::TextEdit::singleline(&mut self.address).hint_text("Найти в интернете или ввести адрес сайта…"));
                    if search.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { self.navigate(); }
                    if ui.button("Искать в Яндексе").clicked() { self.navigate(); }
                    ui.add_space(24.0);
                    ui.label(egui::RichText::new("Быстрый доступ").strong().size(18.0));
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        for (icon, name, subtitle, url) in [
                            ("Я", "Яндекс", "Поиск", "https://ya.ru"),
                            ("✉", "Почта", "Электронная почта", "https://mail.yandex.ru"),
                            ("⌖", "Карты", "Маршруты и места", "https://yandex.ru/maps"),
                            ("▶", "Видео", "Видео и ролики", "https://yandex.ru/video"),
                            ("W", "Wikipedia", "Энциклопедия", "https://ru.wikipedia.org"),
                            ("⌘", "GitHub", "Разработка", "https://github.com"),
                        ] {
                            if Self::card(ui, icon, name, subtitle) { self.open_link(name, url); }
                        }
                    });
                });
                ui.add_space(28.0);
                ui.separator();
                ui.label(egui::RichText::new(&self.status).color(muted));
                ui.add_space(8.0);
                ui.label(egui::RichText::new("Важно: это пока интерфейс-прототип. Сайты открываются во внешнем браузере; встроенный веб-движок ещё не подключён.").small().color(muted));
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ЯRust — браузер")
            .with_inner_size([1080.0, 720.0])
            .with_min_inner_size([760.0, 540.0]),
        ..Default::default()
    };
    eframe::run_native("ЯRust — браузер", options, Box::new(|_cc| Ok(Box::<BrowserApp>::default())))
}
