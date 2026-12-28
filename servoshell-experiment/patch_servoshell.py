from __future__ import annotations

import argparse
from pathlib import Path
import sys


def replace_once(source: str, old: str, new: str, label: str) -> str:
    count = source.count(old)
    if count != 1:
        raise RuntimeError(f"{label}: expected exactly one matching source block, found {count}")
    return source.replace(old, new, 1)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--servo-root", required=True, type=Path)
    parser.add_argument("--project-root", required=True, type=Path)
    args = parser.parse_args()

    servo_root = args.servo_root.resolve()
    gui_path = servo_root / "ports" / "servoshell" / "desktop" / "gui.rs"

    if not (servo_root / "Cargo.toml").is_file() or not gui_path.is_file():
        raise RuntimeError("The checked-out Servo source tree is incomplete.")

    source = gui_path.read_text(encoding="utf-8")

    source = replace_once(
        source,
        "    location_dirty: bool,\n",
        "    location_dirty: bool,\n\n    /// Search text for the native application start page.\n    newtab_search: String,\n",
        "native new-tab search state",
    )
    source = replace_once(
        source,
        "            location_dirty: false,\n",
        "            location_dirty: false,\n            newtab_search: String::new(),\n",
        "native new-tab search initialization",
    )
    source = replace_once(
        source,
        "        context.egui_ctx.set_fonts(font_definitions);",
        """        context.egui_ctx.set_fonts(font_definitions);
        let mut visuals = egui::Visuals::light();
        visuals.hyperlink_color = egui::Color32::from_rgb(252, 63, 29);
        visuals.selection.bg_fill = egui::Color32::from_rgb(255, 222, 214);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(255, 239, 235);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(255, 226, 218);
        context.egui_ctx.set_visuals(visuals);""",
        "Yandex accent theme",
    )
    source = replace_once(
        source,
        '                    .fill(ctx.style().visuals.window_fill)\n                    .inner_margin(4.0);',
        '                    .fill(egui::Color32::from_rgb(250, 250, 252))\n                    .inner_margin(4.0);',
        "toolbar surface",
    )
    source = replace_once(
        source,
        '                            let back_button =\n',
        """                            ui.label(
                                egui::RichText::new("Я")
                                    .size(22.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(252, 63, 29)),
                            )
                            .on_hover_text("YandexRust Privacy");
                            ui.add_space(7.0);

                            let back_button =
""",
        "native toolbar brand",
    )
    source = replace_once(
        source,
        '                                            .hint_text("Search or enter address"),',
        '                                            .hint_text("Поиск в Яндексе или введите адрес"),',
        "Russian address bar placeholder",
    )

    marker = "                                    let mut experimental_preferences_enabled =\n"
    if source.count(marker) != 1:
        raise RuntimeError("Experimental preferences toggle marker not found exactly once.")
    start = source.index(marker)
    end_marker = "                                    let location_id ="
    end = source.index(end_marker, start)
    source = source[:start] + source[end:]

    source = replace_once(
        source,
        '                            ui.add_space(2.0);\n\n                            ui.allocate_ui_with_layout(',
        """                            let home_button = ui.add(Gui::toolbar_button("⌂"));
                            home_button.widget_info(|| {
                                let mut info = WidgetInfo::new(WidgetType::Button);
                                info.label = Some("Главная".into());
                                info
                            });
                            if home_button.clicked() {
                                *location_dirty = false;
                                window.queue_user_interface_command(
                                    UserInterfaceCommand::Go("servo:newtab".into()),
                                );
                            }
                            ui.add_space(2.0);

                            ui.allocate_ui_with_layout(""",
        "native home button",
    )

    source = replace_once(
        source,
        "                if ctx.add(panel).gained_focus() {\n                    self.webview_widget_focused = true;\n                }",
        """                let is_native_newtab = webview_active &&
                    webview.url().is_some_and(|url| url.as_str() == "servo:newtab");

                if is_native_newtab {
                    egui::CentralPanel::default().show_inside(ctx, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space((ui.available_height() * 0.18).max(28.0));
                            ui.label(
                                egui::RichText::new("Я")
                                    .size(64.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(252, 63, 29)),
                            );
                            ui.add_space(8.0);
                            ui.heading("YandexRust Privacy");
                            ui.add_space(22.0);

                            let search_width = ui.available_width().min(560.0);
                            ui.allocate_ui_with_layout(
                                egui::vec2(search_width, 44.0),
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    let field = ui.add_sized(
                                        [search_width - 104.0, 40.0],
                                        egui::TextEdit::singleline(&mut self.newtab_search)
                                            .hint_text("Найти в Яндексе или ввести адрес"),
                                    );
                                    let enter = field.lost_focus() &&
                                        ui.input(|input| input.key_pressed(egui::Key::Enter));
                                    let search = ui.add_sized(
                                        [96.0, 40.0],
                                        egui::Button::new("Найти"),
                                    );
                                    if search.clicked() || enter {
                                        let value = self.newtab_search.trim().to_string();
                                        if !value.is_empty() {
                                            let target = if value.starts_with("https://") ||
                                                value.starts_with("http://") ||
                                                value.contains('.')
                                            {
                                                value
                                            } else {
                                                let encoded: String =
                                                    url::form_urlencoded::byte_serialize(value.as_bytes()).collect();
                                                format!("https://yandex.ru/search/?text={encoded}")
                                            };
                                            window.queue_user_interface_command(
                                                UserInterfaceCommand::Go(target),
                                            );
                                        }
                                    }
                                },
                            );

                            ui.add_space(34.0);
                            ui.label(
                                egui::RichText::new("Быстрый доступ")
                                    .size(17.0)
                                    .strong(),
                            );
                            ui.add_space(12.0);

                            let tiles = [
                                ("Яндекс", "https://yandex.ru"),
                                ("Почта", "https://mail.yandex.ru"),
                                ("Дзен", "https://dzen.ru"),
                                ("Видео", "https://yandex.ru/video"),
                                ("Карты", "https://yandex.ru/maps"),
                                ("Музыка", "https://music.yandex.ru"),
                                ("Переводчик", "https://translate.yandex.ru"),
                            ];
                            ui.horizontal_wrapped(|ui| {
                                for (label, target) in tiles {
                                    let tile = egui::Button::new(
                                        egui::RichText::new(label).size(15.0),
                                    )
                                    .min_size(egui::vec2(112.0, 58.0));
                                    if ui.add(tile).clicked() {
                                        window.queue_user_interface_command(
                                            UserInterfaceCommand::Go(target.to_string()),
                                        );
                                    }
                                }
                            });
                        });
                    });
                } else if ctx.add(panel).gained_focus() {
                    self.webview_widget_focused = true;
                }""",
        "native application start page",
    )

    gui_path.write_text(source, encoding="utf-8", newline="\n")

    print("Patched ServoShell with an application-native YandexRust start page:")
    print("- the start page is drawn by the Rust/egui desktop application")
    print("- search and quick links navigate the active browser tab")
    print("- no HTML new-tab page is loaded")
    print("- native toolbar branding and Home button are enabled")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as error:
        print(f"Patch failed: {error}", file=sys.stderr)
        raise
