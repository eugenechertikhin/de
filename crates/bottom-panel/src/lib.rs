use egui::{Align, Layout, Ui, vec2};
use ui::{Language, tabs};

#[derive(
    Clone, Copy, Default, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum Tab {
    #[default]
    Log,
    Terminal,
    Ports,
}

#[derive(Default)]
pub struct BottomPanel {
    mode: Mode,
    pub active: Tab,
    pub height: f32,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    #[default]
    Hidden,
    Docked,
    Expanded,
}

impl BottomPanel {
    pub fn restored(visible: bool, expanded: bool, active: Tab, height: f32) -> Self {
        let mode = if !visible {
            Mode::Hidden
        } else if expanded {
            Mode::Expanded
        } else {
            Mode::Docked
        };
        Self {
            mode,
            active,
            height,
        }
    }
    pub fn expanded(&self) -> bool {
        self.mode == Mode::Expanded
    }

    pub fn reveal_editor(&mut self) {
        if self.mode == Mode::Expanded {
            self.toggle_size();
        }
    }
    pub fn visible(&self) -> bool {
        self.mode != Mode::Hidden
    }

    pub fn toggle(&mut self) {
        self.mode = if self.visible() {
            Mode::Hidden
        } else {
            Mode::Docked
        };
    }

    fn toggle_size(&mut self) {
        self.mode = match self.mode {
            Mode::Docked => Mode::Expanded,
            Mode::Expanded => Mode::Docked,
            Mode::Hidden => Mode::Hidden,
        };
    }

    /// Возвращает true, если центральная область в этом кадре занята панелью.
    pub fn show(&mut self, ui: &mut Ui, lang: Language) -> bool {
        if !self.visible() {
            return false;
        }
        let expanded = self.mode == Mode::Expanded;
        let frame = egui::Frame::NONE.fill(ui::theme::current(ui).tabs.background);
        if expanded {
            egui::CentralPanel::default()
                .frame(frame)
                .show(ui, |ui| self.contents(ui, lang));
        } else {
            self.height = egui::Panel::bottom("bottom")
                .frame(frame)
                .resizable(true)
                .default_size(self.height)
                .size_range(72. ..=(ui.available_height() - 120.).max(72.))
                .show(ui, |ui| self.contents(ui, lang))
                .response
                .rect
                .height();
        }
        expanded
    }

    fn contents(&mut self, ui: &mut Ui, lang: Language) {
        ui.set_min_size(ui.available_size());
        ui.spacing_mut().item_spacing.y = 0.;
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), tabs::HEIGHT),
            Layout::right_to_left(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 2.;
                if icon_button(
                    ui,
                    egui::include_image!("../../../assets/interface/close.svg"),
                    11.,
                    lang.text("Close panel", "Закрыть панель"),
                ) {
                    self.toggle();
                }
                let label = if self.mode == Mode::Expanded {
                    lang.text("Restore panel size", "Вернуть размер панели")
                } else {
                    lang.text("Expand panel", "Развернуть панель")
                };
                if icon_button(
                    ui,
                    egui::include_image!("../../../assets/interface/expand.svg"),
                    15.,
                    label,
                ) {
                    self.toggle_size();
                }
                tabs::strip(ui, |ui| {
                    for (tab, title) in [
                        (Tab::Log, lang.text("Log", "Журнал")),
                        (Tab::Terminal, lang.text("Terminal", "Терминал")),
                        (Tab::Ports, lang.text("Ports", "Порты")),
                    ] {
                        if tabs::header(ui, tab, title, self.active == tab, None).selected {
                            self.active = tab;
                        }
                    }
                });
            },
        );
        ui.push_id(self.active, |ui| {
            egui::Frame::NONE
                .fill(ui::theme::current(ui).panels.bottom)
                .show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                });
        });
    }
}

fn icon_button(ui: &mut Ui, source: egui::ImageSource<'static>, size: f32, label: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(26., 26.), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    if response.hovered() || response.has_focus() {
        ui.painter()
            .rect_filled(rect, 4, ui.visuals().widgets.hovered.weak_bg_fill);
    }
    egui::Image::new(source)
        .tint(ui::theme::current(ui).panels.icons)
        .paint_at(
            ui,
            egui::Rect::from_center_size(rect.center(), vec2(size, size)),
        );
    response.on_hover_text(label).clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expand_and_restore() {
        let mut panel = BottomPanel::default();
        assert!(!panel.visible());
        panel.toggle();
        assert_eq!(panel.mode, Mode::Docked);
        panel.toggle_size();
        assert_eq!(panel.mode, Mode::Expanded);
        panel.toggle_size();
        assert_eq!(panel.mode, Mode::Docked);
    }

    #[test]
    fn reopen_docked_with_selected_tab() {
        let mut panel = BottomPanel::default();
        panel.toggle();
        panel.active = Tab::Terminal;
        panel.toggle_size();
        panel.toggle();
        assert!(!panel.visible());
        panel.toggle();
        assert_eq!(panel.mode, Mode::Docked);
        assert!(panel.active == Tab::Terminal);
    }
}
