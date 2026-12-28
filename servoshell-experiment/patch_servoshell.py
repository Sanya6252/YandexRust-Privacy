from __future__ import annotations

import argparse
from pathlib import Path
import shutil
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
    project_root = args.project_root.resolve()
    assets = project_root / "servoshell-experiment"
    resource_dir = servo_root / "resources" / "resource_protocol"
    gui_path = servo_root / "ports" / "servoshell" / "desktop" / "gui.rs"

    if not (servo_root / "Cargo.toml").is_file() or not gui_path.is_file():
        raise RuntimeError("The checked-out Servo source tree is incomplete.")

    shutil.copyfile(assets / "newtab.html", resource_dir / "newtab.html")
    shutil.copyfile(assets / "newtab.css", resource_dir / "newtab.css")

    source = gui_path.read_text(encoding="utf-8")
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
                                info.label = Some("Home".into());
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

    gui_path.write_text(source, encoding="utf-8", newline="\n")

    print("Patched ServoShell v0.9.0:")
    print("- installed the Russian YandexRust new-tab page")
    print("- applied the red accent to native toolbar controls")
    print("- added YandexRust branding and a Home button")
    print("- removed Servo's experimental-preferences toggle from release UI")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as error:
        print(f"Patch failed: {error}", file=sys.stderr)
        raise
