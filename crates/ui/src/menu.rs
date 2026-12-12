use crate::Language;

fn titles(lang: Language) -> [&'static str; 8] {
    [
        lang.text("File", "Файл"),
        lang.text("View", "Вид"),
        lang.text("Edit", "Правка"),
        lang.text("Text", "Текст"),
        lang.text("Go", "Переход"),
        lang.text("Run", "Запуск"),
        lang.text("Window", "Окно"),
        lang.text("Help", "Справка"),
    ]
}

use eframe::egui;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Open,
    Recent(PathBuf),
    New,
    Window,
    Save,
    SaveAs,
    Autosave,
    Close,
    CloseProject,
    CloseWindow,
    Quit,
    RemoveProject(PathBuf),
    SelectProject(PathBuf),
    File(PathBuf),
    SelectTab(usize),
    CloseTab(usize),
}

struct Entry {
    title: &'static str,
    command: Command,
    key: Option<egui::Key>,
    shift: bool,
}

fn entries(lang: Language) -> [Entry; 10] {
    use Command::*;
    use egui::Key::*;
    let item = |command, en, ru, key, shift| Entry {
        command,
        title: lang.text(en, ru),
        key,
        shift,
    };
    [
        item(Open, "Open project…", "Открыть проект…", Some(O), false),
        item(New, "New file", "Новый файл", Some(N), false),
        item(Window, "New window", "Новое окно", Some(N), true),
        item(Save, "Save", "Сохранить", Some(S), false),
        item(SaveAs, "Save as…", "Сохранить как…", Some(S), true),
        item(Autosave, "Autosave", "Автосохранение", None, false),
        item(Close, "Close", "Закрыть", Some(W), false),
        item(
            CloseProject,
            "Close project",
            "Закрыть проект",
            Some(W),
            true,
        ),
        item(CloseWindow, "Close window", "Закрыть окно", Some(W), false),
        item(Quit, "Quit", "Выйти", Some(Q), false),
    ]
}

#[cfg(not(target_os = "macos"))]
fn shortcut(item: &Entry) -> Option<egui::KeyboardShortcut> {
    let modifiers = egui::Modifiers {
        ctrl: true,
        shift: item.shift,
        alt: item.command == Command::CloseWindow,
        ..Default::default()
    };
    Some(egui::KeyboardShortcut::new(modifiers, item.key?))
}

#[cfg(not(target_os = "macos"))]
pub fn show(
    ui: &mut egui::Ui,
    lang: Language,
    recent: &[PathBuf],
    autosave: bool,
    action: &mut Option<Command>,
) {
    let items = entries(lang);
    ui.input_mut(|input| {
        for item in items.iter().rev() {
            if let Some(key) = shortcut(item)
                && input.consume_shortcut(&key)
            {
                *action = Some(item.command.clone());
                break;
            }
        }
    });
    egui::MenuBar::new().ui(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 1.;
        ui.spacing_mut().button_padding = egui::vec2(7., 3.);
        for (i, title) in titles(lang).into_iter().enumerate() {
            ui.menu_button(title, |ui| {
                if i != 0 {
                    return;
                }
                for item in &items {
                    if matches!(item.command, Command::New | Command::Close) {
                        ui.separator();
                    }
                    let mut button = egui::Button::new(item.title);
                    if let Some(key) = shortcut(item) {
                        button = button.shortcut_text(ui.ctx().format_shortcut(&key));
                    } else {
                        button = button.selected(autosave);
                    }
                    if ui.add(button).clicked() {
                        *action = Some(item.command.clone());
                        ui.close();
                    }
                    if item.command == Command::Open {
                        ui.menu_button(
                            lang.text("Open recent", "Открыть недавние"),
                            |ui| {
                                if recent.is_empty() {
                                    ui.weak(
                                        lang.text("No recent projects", "Нет недавних проектов"),
                                    );
                                }
                                for path in recent {
                                    if ui.button(path.display().to_string()).clicked() {
                                        *action = Some(Command::Recent(path.clone()));
                                        ui.close();
                                    }
                                }
                            },
                        );
                    }
                }
            });
        }
    });
}

#[cfg(target_os = "macos")]
mod native;
#[cfg(target_os = "macos")]
pub use native::{install, take, update};

#[cfg(not(target_os = "macos"))]
pub fn update(_: Language, _: &[PathBuf], _: bool) {}
#[cfg(not(target_os = "macos"))]
pub fn take() -> Option<Command> {
    None
}
