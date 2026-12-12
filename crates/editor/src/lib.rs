use egui::{Rect, Ui};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use ui::{Language, menu::Command, tabs};

#[derive(Default)]
struct Tab {
    id: u64,
    filename: Option<PathBuf>,
    text: String,
    saved: String,
    git_changed: bool,
}

impl Tab {
    fn name(&self) -> &str {
        self.filename
            .as_deref()
            .and_then(Path::file_name)
            .and_then(|s| s.to_str())
            .unwrap_or("unnamed")
    }

    fn modified(&self) -> bool {
        self.text != self.saved
    }
}

#[derive(Default)]
pub struct Tabs {
    items: Vec<Tab>,
    active: Option<usize>,
    next_id: u64,
    pub action: Option<Command>,
    reveal: bool,
}

impl Tabs {
    pub fn create(&mut self) {
        self.active = Some(self.items.len());
        self.items.push(Tab {
            id: self.next_id,
            ..Default::default()
        });
        self.next_id += 1;
        self.reveal = true;
    }

    pub fn active(&self) -> Option<usize> {
        self.active
    }
    pub fn select(&mut self, index: usize) {
        self.active = Some(index);
        self.reveal = true;
    }
    pub fn path(&self, index: usize) -> Option<&Path> {
        self.items[index].filename.as_deref()
    }
    pub fn modified(&self, index: usize) -> bool {
        self.items[index].modified()
    }
    pub fn dirty(&self) -> Vec<usize> {
        self.items
            .iter()
            .enumerate()
            .filter_map(|(i, t)| t.modified().then_some(i))
            .collect()
    }
    pub fn paths(&self) -> impl Iterator<Item = &Path> {
        self.items.iter().filter_map(|t| t.filename.as_deref())
    }
    pub fn open(&mut self, path: &Path) -> io::Result<()> {
        let path = path.canonicalize()?;
        if let Some(index) = self
            .items
            .iter()
            .position(|t| t.filename.as_ref() == Some(&path))
        {
            self.select(index);
            return Ok(());
        }
        if !path.is_file() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let text = fs::read_to_string(&path)?;
        self.create();
        let tab = self.items.last_mut().unwrap();
        tab.filename = Some(path);
        tab.saved = text.clone();
        tab.text = text;
        Ok(())
    }
    pub fn autosave(&mut self) -> io::Result<()> {
        if let Some(index) = self.active
            && self.modified(index)
            && let Some(path) = self.items[index].filename.clone()
        {
            self.save(index, &path)?;
        }
        Ok(())
    }

    pub fn save(&mut self, index: usize, path: &Path) -> io::Result<()> {
        let path = if path.try_exists()? {
            path.canonicalize()?
        } else {
            let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
            parent
                .canonicalize()?
                .join(path.file_name().ok_or(io::ErrorKind::InvalidInput)?)
        };
        if self
            .items
            .iter()
            .enumerate()
            .any(|(i, t)| i != index && t.filename.as_ref() == Some(&path))
        {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        let tab = &mut self.items[index];
        if tab.filename.as_ref() == Some(&path)
            && path.exists()
            && fs::read(&path)? != tab.saved.as_bytes()
        {
            return Err(io::ErrorKind::ResourceBusy.into());
        }
        let mut temp =
            tempfile::NamedTempFile::new_in(path.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
        if let Ok(meta) = path.metadata() {
            temp.as_file().set_permissions(meta.permissions())?;
        }
        temp.write_all(tab.text.as_bytes())?;
        temp.as_file().sync_all()?;
        temp.persist(&path)?;
        tab.filename = Some(path);
        tab.saved.clone_from(&tab.text);
        Ok(())
    }

    pub fn close(&mut self, index: usize) {
        self.items.remove(index);
        self.active = self.active.and_then(|active| {
            if self.items.is_empty() {
                None
            } else if index < active || active == self.items.len() {
                Some(active - 1)
            } else {
                Some(active)
            }
        });
        self.reveal = true;
    }

    pub fn show(&mut self, ui: &mut Ui, lang: Language, line_numbers: bool) {
        let Some(active) = self.active else {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(ui::theme::current(ui).editor.background))
                .show(ui, |_| {});
            return;
        };
        egui::Panel::top("tabs")
            .exact_size(tabs::HEIGHT)
            .resizable(false)
            .frame(egui::Frame::NONE.fill(ui::theme::current(ui).tabs.background))
            .show(ui, |ui| self.bar(ui, lang));

        let tab = &mut self.items[active];
        editor(ui, tab, line_numbers);
    }

    fn bar(&mut self, ui: &mut Ui, lang: Language) {
        tabs::strip(ui, |ui| {
            for (index, tab) in self.items.iter().enumerate() {
                let active = self.active == Some(index);
                let response = tabs::header(
                    ui,
                    tab.id,
                    tab.name(),
                    active,
                    Some(tabs::FileControls {
                        git_changed: tab.git_changed,
                        modified: tab.modified(),
                        close_label: lang.text("Close tab", "Закрыть вкладку"),
                    }),
                );
                if active && self.reveal {
                    ui.scroll_to_rect(response.rect, None);
                    self.reveal = false;
                }
                if response.selected {
                    self.action = Some(Command::SelectTab(index));
                }
                if response.closed {
                    self.action = Some(Command::CloseTab(index));
                }
            }
        });
    }
}

fn editor(ui: &mut Ui, tab: &mut Tab, line_numbers: bool) {
    let palette = ui::theme::current(ui).editor;
    let font = egui::TextStyle::Monospace.resolve(ui.style());
    let color = palette.text;
    let gutter = if line_numbers {
        let lines = tab.text.bytes().filter(|&b| b == b'\n').count() + 1;
        let digits = lines.to_string().len().max(2);
        let width = ui
            .painter()
            .layout_no_wrap("0".repeat(digits), font.clone(), color)
            .size()
            .x;
        width + 20.
    } else {
        0.
    };
    egui::CentralPanel::default()
        .frame(
            egui::Frame::NONE
                .fill(ui::theme::current(ui).editor.background)
                .inner_margin(egui::Margin::symmetric(10, 12)),
        )
        .show(ui, |ui| {
            let mut area = ui.available_rect_before_wrap();
            area.min.x += gutter;
            let mut content = ui.new_child(egui::UiBuilder::new().max_rect(area));
            content.shrink_clip_rect(area);
            content.visuals_mut().selection.bg_fill = palette.selection;
            content.visuals_mut().text_cursor.stroke.color = palette.cursor;
            let output = egui::ScrollArea::both()
                .id_salt(("scroll", tab.id))
                .auto_shrink([false, false])
                .show(&mut content, |ui| {
                    // Одна строка текста соответствует одной строке нумерации.
                    let mut layout = |ui: &Ui, text: &dyn egui::TextBuffer, _: f32| {
                        ui.painter()
                            .layout_no_wrap(text.as_str().to_owned(), font.clone(), color)
                    };
                    egui::TextEdit::multiline(&mut tab.text)
                        .id_salt(("editor", tab.id))
                        .code_editor()
                        .frame(egui::Frame::NONE)
                        .min_size(ui.available_size())
                        .layouter(&mut layout)
                        .show(ui)
                });
            if !line_numbers {
                return;
            }
            let edit = output.inner;
            let visible = output.inner_rect;
            let painter = ui
                .painter()
                .with_clip_rect(Rect::from_min_max(ui.min_rect().min, visible.max));
            let x = visible.left() - 10.;
            painter.vline(x, visible.y_range(), (1., palette.separator));
            let rows = &edit.galley.rows;
            let first =
                rows.partition_point(|row| edit.galley_pos.y + row.rect().bottom() < visible.top());
            for (index, row) in rows.iter().enumerate().skip(first) {
                let y = edit.galley_pos.y + row.pos.y;
                if y > visible.bottom() {
                    break;
                }
                painter.text(
                    egui::pos2(x - 10., y),
                    egui::Align2::RIGHT_TOP,
                    (index + 1).to_string(),
                    font.clone(),
                    palette.line_numbers,
                );
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirty_tab_survives_switch() {
        let mut tabs = Tabs::default();
        tabs.create();
        tabs.items[0].text.push_str("abc");
        tabs.create();
        assert!(tabs.items[1].text.is_empty());
        assert_eq!(tabs.dirty(), vec![0]);
        assert_eq!(tabs.items[0].text, "abc");
        assert_eq!(tabs.active, Some(1));
    }

    #[test]
    fn reverting_text_clears_only_modified_flag() {
        let mut tab = Tab {
            git_changed: true,
            saved: "original".into(),
            ..Default::default()
        };
        assert!(tab.modified());
        tab.text.clone_from(&tab.saved);
        assert!(!tab.modified());
        assert!(tab.git_changed);
    }

    #[test]
    fn closing_neighbour_keeps_active_buffer() {
        let mut tabs = Tabs::default();
        tabs.create();
        tabs.create();
        tabs.items[1].text.push('a');
        tabs.close(0);
        assert_eq!(tabs.active, Some(0));
        assert_eq!(tabs.items[0].text, "a");
        assert_eq!(tabs.items[0].id, 1);
    }

    #[test]
    fn empty_on_start_and_after_last_close() {
        let mut tabs = Tabs::default();
        assert_eq!(tabs.active(), None);
        tabs.autosave().unwrap();
        tabs.create();
        tabs.close(0);
        assert!(tabs.items.is_empty());
        assert_eq!(tabs.active(), None);
        tabs.autosave().unwrap();
        tabs.create();
        assert_eq!(tabs.active(), Some(0));
        assert_eq!(tabs.items[0].name(), "unnamed");
    }

    #[test]
    fn save_as_changes_target_without_replacing_original() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("one.txt");
        let b = dir.path().join("two.txt");
        fs::write(&a, "исходный").unwrap();
        let mut tabs = Tabs::default();
        tabs.open(&a).unwrap();
        tabs.items[0].text.push('!');
        tabs.open(&a).unwrap();
        assert_eq!(tabs.items.len(), 1);
        tabs.save(0, &b).unwrap();
        assert_eq!(tabs.items[0].name(), "two.txt");
        assert!(!tabs.modified(0));
        assert_eq!(fs::read_to_string(a).unwrap(), "исходный");
        assert_eq!(fs::read_to_string(b).unwrap(), "исходный!");
    }

    #[test]
    fn external_change_preserves_both_versions() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().canonicalize().unwrap().join("code");
        let mut tabs = Tabs::default();
        tabs.create();
        tabs.items[0].text = "base".into();
        tabs.save(0, &path).unwrap();
        tabs.items[0].text = "mine".into();
        fs::write(&path, "theirs").unwrap();
        assert!(tabs.save(0, &path).is_err());
        assert!(tabs.modified(0));
        assert_eq!(tabs.items[0].text, "mine");
        assert_eq!(fs::read_to_string(path).unwrap(), "theirs");
    }

    #[test]
    fn failed_save_keeps_dirty_buffer_and_name() {
        let dir = tempfile::tempdir().unwrap();
        let mut tabs = Tabs::default();
        tabs.create();
        tabs.items[0].text = "draft".into();
        assert!(tabs.save(0, &dir.path().join("missing/file")).is_err());
        assert_eq!(tabs.items[0].name(), "unnamed");
        assert!(tabs.modified(0));
    }

    #[test]
    fn autosave_skips_drafts_and_updates_named_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("note.txt");
        let mut tabs = Tabs::default();
        tabs.create();
        tabs.items[0].text = "draft".into();
        tabs.autosave().unwrap();
        assert!(tabs.modified(0));
        assert!(tabs.path(0).is_none());
        tabs.save(0, &path).unwrap();
        tabs.items[0].text.push_str(" revised");
        tabs.autosave().unwrap();
        assert_eq!(fs::read_to_string(path).unwrap(), "draft revised");
        assert!(!tabs.modified(0));
    }
}
