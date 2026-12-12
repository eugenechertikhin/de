use crate::{Language, explorer};
use eframe::egui::{self, Ui, vec2};
use project::Session;

#[derive(Default)]
pub struct Panels {
    pub left_visible: bool,
    pub right_visible: bool,
    pub left_width: f32,
    pub right_width: f32,
    pub action: Option<crate::menu::Command>,
    pub autosave: bool,
}

#[derive(Clone, Copy)]
enum Side {
    Left,
    Bottom,
    Right,
}

fn toggle(ui: &mut Ui, side: Side, visible: bool, label: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(26., 26.), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, visible, label));
    let painter = ui.painter();
    if response.hovered() || response.has_focus() {
        painter.rect_filled(rect, 5, ui.visuals().widgets.hovered.weak_bg_fill);
    }
    let icon = rect.shrink(5.);
    let color = crate::theme::current(ui).panels.icons;
    if visible {
        let mut fill = icon;
        match side {
            Side::Left => fill.max.x = icon.left() + 6.,
            Side::Bottom => fill.min.y = icon.bottom() - 6.,
            Side::Right => fill.min.x = icon.right() - 6.,
        }
        painter.with_clip_rect(fill).rect_filled(icon, 3, color);
    }
    painter.rect_stroke(icon, 3, (1.3, color), egui::StrokeKind::Inside);
    response.on_hover_text(label).clicked()
}

impl Panels {
    pub fn show_explorer(&mut self) {
        self.left_visible = true;
    }
    /// Возвращает true при нажатии переключателя нижней панели.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        lang: Language,
        session: &Session,
        bottom_visible: bool,
        selected: Option<&std::path::Path>,
        active_file: Option<&std::path::Path>,
    ) -> bool {
        let mut toggle_bottom = false;
        self.toolbar(ui, lang, bottom_visible, &mut toggle_bottom, session);
        if self.left_visible {
            self.left_width = explorer::show(
                ui,
                lang,
                session,
                selected,
                active_file,
                &mut self.action,
                self.left_width,
            );
        }
        // Боковые панели занимают всю высоту до выделения места нижней.
        if self.right_visible {
            self.right_width = egui::Panel::right("right")
                .frame(egui::Frame::NONE.fill(crate::theme::current(ui).panels.right))
                .resizable(true)
                .default_size(self.right_width)
                .size_range(120. ..=(ui.available_width() - 200.).max(120.))
                .show(ui, |ui| ui.set_min_size(ui.available_size()))
                .response
                .rect
                .width();
        }
        toggle_bottom
    }

    fn toolbar(
        &mut self,
        ui: &mut Ui,
        lang: Language,
        bottom_visible: bool,
        toggle_bottom: &mut bool,
        session: &Session,
    ) {
        #[cfg(target_os = "macos")]
        let _ = session;
        let frame = egui::Frame::NONE
            .fill(ui.visuals().panel_fill)
            .inner_margin(egui::Margin::symmetric(6, 2));
        egui::Panel::top("toolbar")
            .resizable(false)
            .exact_size(30.)
            .frame(frame)
            .show(ui, |ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 2.;
                    if toggle(
                        ui,
                        Side::Right,
                        self.right_visible,
                        lang.text("Right panel", "Правая панель"),
                    ) {
                        self.right_visible = !self.right_visible;
                    }
                    if toggle(
                        ui,
                        Side::Bottom,
                        bottom_visible,
                        lang.text("Bottom panel", "Нижняя панель"),
                    ) {
                        *toggle_bottom = true;
                    }
                    if toggle(
                        ui,
                        Side::Left,
                        self.left_visible,
                        lang.text("Left panel", "Левая панель"),
                    ) {
                        self.left_visible = !self.left_visible;
                    }
                    #[cfg(not(target_os = "macos"))]
                    crate::menu::show(ui, lang, &session.recent, self.autosave, &mut self.action);
                    #[cfg(target_os = "macos")]
                    {
                        let (_, drag) = ui.allocate_exact_size(
                            vec2(ui.available_width(), 26.),
                            egui::Sense::drag(),
                        );
                        if drag.drag_started() {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                        }
                    }
                });
            });
    }
}
