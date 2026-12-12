use eframe::egui::{self, Rect, Sense, Ui, vec2};

pub const HEIGHT: f32 = 34.;

pub struct FileControls {
    pub git_changed: bool,
    pub modified: bool,
    pub close_label: &'static str,
}

pub struct TabResponse {
    pub rect: Rect,
    pub selected: bool,
    pub closed: bool,
}

pub fn strip(ui: &mut Ui, contents: impl FnOnce(&mut Ui)) {
    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
        egui::ScrollArea::horizontal()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 0.;
                contents(ui);
            });
    });
}

pub fn header(
    ui: &mut Ui,
    key: impl egui::AsIdSalt,
    title: &str,
    active: bool,
    controls: Option<FileControls>,
) -> TabResponse {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let palette = crate::theme::current(ui).tabs;
    let color = if active {
        palette.active_text
    } else {
        palette.text
    };
    let painter = ui.painter();
    let name = painter.layout_no_wrap(title.into(), font.clone(), color);

    let width = if controls.is_some() {
        (name.size().x + 80.).max(128.)
    } else {
        name.size().x + 22.
    };
    let (_, rect) = ui.allocate_space(vec2(width, HEIGHT));
    let id = ui.make_persistent_id(key);
    let close_rect = Rect::from_center_size(rect.right_center() - vec2(15., 0.), vec2(24., 24.));
    let mut title_rect = rect;
    if controls.is_some() {
        title_rect.max.x = close_rect.left();
    }
    let select = ui.interact(title_rect, id, Sense::click());
    if select.clicked() {
        ui.scroll_to_rect(rect, None);
    }
    let v = ui.visuals();
    let painter = ui.painter();
    if active {
        painter.rect_filled(rect, 0, palette.active);
    } else if select.hovered() {
        painter.rect_filled(rect, 0, v.widgets.hovered.weak_bg_fill);
    }
    painter.vline(rect.right(), rect.y_range(), (1., palette.separator));
    let origin = rect.left_center() + vec2(11., -name.size().y / 2.);
    painter.galley(origin, name, color);
    let mut response = TabResponse {
        rect,
        selected: select.clicked(),
        closed: false,
    };
    let Some(controls) = controls else {
        return response;
    };
    let close = ui.interact(close_rect, id.with("close"), Sense::click());
    let cap = painter.layout_no_wrap("M".into(), font.clone(), color);
    for (show, marker, offset) in [
        (controls.git_changed, "U", 28.),
        (controls.modified, "M", 12.),
    ] {
        if show {
            painter.text(
                close_rect.left_center() - vec2(offset, 0.),
                egui::Align2::CENTER_CENTER,
                marker,
                font.clone(),
                palette.indicator,
            );
        }
    }
    if close.hovered() || close.has_focus() {
        painter.rect_filled(close_rect.shrink(2.), 4, v.widgets.hovered.weak_bg_fill);
    }
    // Высота и положение крестика совпадают с видимой частью заглавной M.
    let bounds = cap.mesh_bounds;
    let center = egui::pos2(close_rect.center().x, origin.y + bounds.center().y);
    let icon = Rect::from_center_size(center, egui::Vec2::splat(bounds.height()));
    egui::Image::new(egui::include_image!("../../../assets/interface/close.svg"))
        .tint(color)
        .paint_at(ui, icon);
    response.closed = close.on_hover_text(controls.close_label).clicked();
    response
}
