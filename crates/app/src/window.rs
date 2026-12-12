use eframe::egui;
use project::Session;
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult};
use std::{
    io,
    path::{Path, PathBuf},
};
use ui::{Language, menu::Command};

#[derive(Default)]
pub struct Window {
    pub session: Session,
    pub size: crate::config::WindowSize,
    pub tabs: editor::Tabs,
    panels: ui::Panels,
    bottom: bottom_panel::BottomPanel,
    selected: Option<PathBuf>,
    choosing: bool,
}

impl Window {
    pub fn restored(config: &crate::config::Config) -> Self {
        let p = config.panels;
        Self {
            size: config.window,
            panels: ui::Panels {
                left_visible: p.left_visible,
                left_width: p.left_width,
                right_visible: p.right_visible,
                right_width: p.right_width,
                ..Default::default()
            },
            bottom: bottom_panel::BottomPanel::restored(
                p.bottom_visible,
                p.bottom_expanded,
                p.bottom_active_tab,
                p.bottom_height,
            ),
            ..Default::default()
        }
    }

    pub fn layout(&self) -> crate::config::Panels {
        crate::config::Panels {
            left_visible: self.panels.left_visible,
            left_width: self.panels.left_width,
            right_visible: self.panels.right_visible,
            right_width: self.panels.right_width,
            bottom_visible: self.bottom.visible(),
            bottom_height: self.bottom.height,
            bottom_active_tab: self.bottom.active,
            bottom_expanded: self.bottom.expanded(),
        }
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        lang: Language,
        config: &crate::config::Config,
    ) -> Option<Command> {
        ui.input(|input| {
            let v = input.viewport();
            if v.minimized != Some(true)
                && v.maximized != Some(true)
                && v.fullscreen != Some(true)
                && let Some(rect) = v.inner_rect
                && rect.width() >= 600.
                && rect.height() >= 360.
            {
                self.size = crate::config::WindowSize {
                    width: rect.width(),
                    height: rect.height(),
                };
            }
        });
        self.panels.autosave = config.settings.autosave;
        ui::status(ui, lang);
        if self.panels.show(
            ui,
            lang,
            &self.session,
            self.bottom.visible(),
            self.selected.as_deref(),
            self.tabs.active().and_then(|index| self.tabs.path(index)),
        ) {
            self.bottom.toggle();
        }
        if !self.bottom.show(ui, lang) {
            self.tabs.show(ui, lang, config.editor.line_numbers);
        }
        if self.choosing {
            let response =
                egui::Modal::new(ui.make_persistent_id("choose-project")).show(ui.ctx(), |ui| {
                    ui.strong(lang.text("Close project", "Закрыть проект"));
                    for project in &self.session.projects {
                        if ui.button(project.path.display().to_string()).clicked() {
                            self.panels.action = Some(Command::RemoveProject(project.path.clone()));
                            ui.close();
                        }
                    }
                    if ui.button(lang.text("Cancel", "Отмена")).clicked() {
                        ui.close();
                    }
                });
            if response.should_close() {
                self.choosing = false;
            }
        }
        self.panels
            .action
            .take()
            .or_else(|| self.tabs.action.take())
    }

    fn save(&mut self, i: usize, rename: bool, lang: Language) -> io::Result<bool> {
        let existing = self.tabs.path(i);
        let target = if let Some(file) = existing
            && !rename
        {
            file.to_owned()
        } else {
            let mut dialog = FileDialog::new()
                .set_title(lang.text("Save as", "Сохранить как"))
                .set_can_create_directories(true);
            if let Some(folder) = existing
                .and_then(Path::parent)
                .or(self.selected.as_deref())
                .or_else(|| self.session.projects.first().map(|p| p.path.as_path()))
            {
                dialog = dialog.set_directory(folder);
            }
            let name = existing
                .and_then(Path::file_name)
                .and_then(|s| s.to_str())
                .unwrap_or("unnamed");
            let Some(path) = dialog.set_file_name(name).save_file() else {
                return Ok(false);
            };
            path
        };
        self.tabs.save(i, &target)?;
        if Some(i) == self.tabs.active()
            && let Some(owner) = self.session.owner(&target)
        {
            self.selected = Some(owner.path.clone());
        }
        Ok(true)
    }

    fn confirm(&mut self, index: usize, lang: Language) -> io::Result<bool> {
        if !self.tabs.modified(index) {
            return Ok(true);
        }
        let save = lang.text("Save", "Сохранить");
        let discard = lang.text("Don't Save", "Не сохранять");
        let name = self
            .tabs
            .path(index)
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "unnamed".into());
        let result = MessageDialog::new()
            .set_title(lang.text("Save changes?", "Сохранить изменения?"))
            .set_description(format!(
                "{}\n{}\n{}",
                lang.text("Save changes?", "Сохранить изменения?"),
                name,
                lang.text(
                    "Unsaved changes will be lost.",
                    "Несохранённые изменения будут потеряны."
                )
            ))
            .set_buttons(MessageButtons::YesNoCancelCustom(
                save.into(),
                discard.into(),
                lang.text("Cancel", "Отмена").into(),
            ))
            .show();
        use MessageDialogResult::{Custom, No, Yes};
        match result {
            Yes => self.save(index, false, lang),
            Custom(s) if s == save => self.save(index, false, lang),
            No => Result::Ok(true),
            Custom(s) if s == discard => Result::Ok(true),
            _ => Result::Ok(false),
        }
    }

    pub fn confirm_all(&mut self, lang: Language) -> io::Result<bool> {
        for i in self.tabs.dirty() {
            if !self.confirm(i, lang)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub fn set_recent(&mut self, recent: &[PathBuf]) {
        self.session.recent = recent.to_vec();
    }

    pub fn execute(&mut self, cmd: Command, lang: Language, autosave: bool) -> io::Result<()> {
        use Command::*;
        if matches!(cmd, New | File(_) | SelectTab(_)) {
            if autosave && !matches!(cmd, SelectTab(i) if Some(i) == self.tabs.active()) {
                self.tabs.autosave()?;
            }
            self.bottom.reveal_editor();
        }
        match cmd {
            Open => {
                if let Some(path) = FileDialog::new()
                    .set_title(lang.text("Open project", "Открыть проект"))
                    .set_can_create_directories(true)
                    .pick_folder()
                {
                    self.selected = Some(self.session.open(&path)?);
                    self.panels.show_explorer();
                }
            }
            Recent(path) => {
                self.selected = Some(self.session.open(&path)?);
                self.panels.show_explorer();
            }
            SelectProject(path) => self.selected = Some(path),
            File(path) => {
                self.tabs.open(&path)?;
                self.selected = self.session.owner(&path).map(|p| p.path.clone());
            }
            SelectTab(index) => {
                self.tabs.select(index);
                if let Some(p) = self.tabs.path(index).and_then(|p| self.session.owner(p)) {
                    self.selected = Some(p.path.clone());
                }
            }
            New => self.tabs.create(),
            Save | SaveAs => {
                if let Some(index) = self.tabs.active() {
                    self.save(index, cmd == SaveAs, lang)?;
                }
            }
            Close | CloseTab(_) => {
                let index = if let CloseTab(i) = cmd {
                    i
                } else if let Some(active) = self.tabs.active() {
                    active
                } else {
                    return Ok(());
                };
                if self.confirm(index, lang)? {
                    self.tabs.close(index);
                    if let Some(owner) = self
                        .tabs
                        .active()
                        .and_then(|i| self.tabs.path(i))
                        .and_then(|p| self.session.owner(p))
                    {
                        self.selected = Some(owner.path.clone());
                    }
                }
            }
            CloseProject => {
                if let Some(path) = self.selected.take() {
                    self.session.close(&path);
                } else if self.session.projects.len() == 1 {
                    self.session.projects.clear();
                } else {
                    self.choosing = !self.session.projects.is_empty();
                }
            }
            RemoveProject(path) => {
                self.session.close(&path);
                self.selected = None;
                self.choosing = false;
            }
            Window | Quit | CloseWindow | Autosave => unreachable!(),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects_and_tabs_are_per_window() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("example.rs");
        std::fs::write(&path, "fn main() {}").unwrap();
        let mut window = Window::default();
        let other = Window::default();
        window
            .execute(Command::Recent(dir.path().into()), Language::En, false)
            .unwrap();
        window
            .execute(Command::File(path.clone()), Language::En, false)
            .unwrap();
        window.execute(Command::New, Language::En, true).unwrap();
        assert_eq!(window.tabs.active(), Some(1));
        assert_eq!(other.tabs.active(), None);
        assert!(other.session.projects.is_empty());
        window.execute(Command::Close, Language::En, false).unwrap();
        window
            .execute(Command::CloseProject, Language::En, false)
            .unwrap();
        assert!(window.session.projects.is_empty());
        assert_eq!(window.session.recent.len(), 1);
        assert_eq!(window.tabs.path(0).unwrap(), path.canonicalize().unwrap());
    }

    #[test]
    fn file_commands_without_tabs_do_nothing() {
        let mut window = Window::default();
        for cmd in [Command::Save, Command::SaveAs, Command::Close] {
            window.execute(cmd, Language::En, true).unwrap();
            assert_eq!(window.tabs.active(), None);
        }
    }
}
