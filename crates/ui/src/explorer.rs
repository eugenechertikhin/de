use crate::menu::Command;
use crate::{Language, platform::heading};
use eframe::egui::{self, Ui, collapsing_header::CollapsingState, vec2};
use project::Session;
use std::path::Path;

fn header(ui: &mut Ui, lang: Language, session: &Session, action: &mut Option<Command>) {
    ui.horizontal(|ui| {
        ui.add_space(4.);
        ui.label(
            heading(lang.text("Explore", "Обзор"))
                .size(crate::theme::explorer_font(ui).title_font_size),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (rect, button) = ui.allocate_exact_size(vec2(26., 26.), egui::Sense::click());
            if button.hovered() || button.has_focus() {
                ui.painter()
                    .rect_filled(rect, 5, ui.visuals().widgets.hovered.weak_bg_fill);
            }
            for y in [-5., 0., 5.] {
                ui.painter().circle_filled(
                    rect.center() + vec2(0., y),
                    1.4,
                    ui.visuals().text_color(),
                );
            }
            let recent = lang.text("Recent projects", "Недавние проекты");
            let button = button.on_hover_text(recent);
            egui::Popup::menu(&button).show(|ui| {
                ui.label(heading(recent));
                if session.recent.is_empty() {
                    ui.weak(lang.text("No recent projects", "Нет недавних проектов"));
                }
                egui::ScrollArea::vertical()
                    .max_height(280.)
                    .show(ui, |ui| {
                        for path in &session.recent {
                            if ui.button(path.display().to_string()).clicked() {
                                *action = Some(Command::Recent(path.clone()));
                                ui.close();
                            }
                        }
                    });
            });
        });
    });
}

fn chevron(ui: &Ui, center: egui::Pos2, open: bool) {
    let direction = if open { vec2(0., 1.) } else { vec2(1., 0.) };
    let side = direction.rot90() * 4.;
    let start = center - direction * 2.;
    let stroke = egui::Stroke::new(1.4, ui.visuals().weak_text_color());
    ui.painter()
        .line_segment([start + side, center + direction * 2.], stroke);
    ui.painter()
        .line_segment([start - side, center + direction * 2.], stroke);
}

fn section(
    ui: &mut Ui,
    key: impl egui::AsIdSalt,
    title: &str,
    selected: bool,
    body: impl FnOnce(&mut Ui),
) -> bool {
    let id = ui.make_persistent_id(key);
    let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, false);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), 32.), egui::Sense::click());
    if response.clicked() {
        state.toggle(ui);
    }
    if selected {
        ui.painter().rect_filled(
            rect.shrink(2.),
            4,
            crate::theme::current(ui).explorer.active_project,
        );
    } else if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(
            rect.shrink(2.),
            4,
            ui.visuals().widgets.hovered.weak_bg_fill,
        );
    }
    let center = rect.left_center() + vec2(14., 0.);
    chevron(ui, center, state.is_open());
    let mut label = rect;
    label.min.x += 26.;
    label.max.x -= 6.;
    ui.new_child(
        egui::UiBuilder::new()
            .max_rect(label)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    )
    .add(
        egui::Label::new(heading(title))
            .truncate()
            .sense(egui::Sense::hover()),
    );
    state.show_body_unindented(ui, |ui| {
        egui::Frame::NONE
            .inner_margin(egui::Margin {
                left: 26,
                right: 6,
                top: 2,
                bottom: 8,
            })
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.;
                body(ui);
            });
    });
    response.clicked()
}

fn tree(ui: &mut Ui, path: &Path, active_file: Option<&Path>, action: &mut Option<Command>) {
    let id = ui.make_persistent_id(("directory", path));
    let now = ui.input(|i| i.time);
    type Listing = (
        f64,
        std::sync::Arc<Result<Vec<(bool, std::path::PathBuf)>, String>>,
    );
    let listing = ui
        .data_mut(|d| d.get_temp::<Listing>(id))
        .filter(|(time, _)| now - time < 2.);
    let (_, entries) = listing.unwrap_or_else(|| {
        let listing = (
            now,
            std::sync::Arc::new(project::children(path).map_err(|e| e.to_string())),
        );
        ui.data_mut(|d| d.insert_temp(id, listing.clone()));
        listing
    });
    match entries.as_ref() {
        Err(e) => {
            ui.weak(e);
        }
        Ok(list) => {
            for (folder, file) in list {
                let title = file.file_name().unwrap_or_default().to_string_lossy();
                if *folder {
                    egui::CollapsingHeader::new(title.as_ref())
                        .id_salt(file)
                        .icon(|ui, openness, response| {
                            chevron(ui, response.rect.center(), openness >= 0.5)
                        })
                        .show(ui, |ui| tree(ui, file, active_file, action));
                } else {
                    let active = active_file == Some(file.as_path());
                    let background = if active {
                        crate::theme::current(ui).explorer.active_file
                    } else {
                        egui::Color32::TRANSPARENT
                    };
                    let row = egui::Frame::NONE
                        .fill(background)
                        .corner_radius(4)
                        .inner_margin(egui::Margin::symmetric(8, 4))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.add(
                                egui::Label::new(title.as_ref())
                                    .truncate()
                                    .sense(egui::Sense::hover()),
                            );
                        });
                    if row
                        .response
                        .interact(egui::Sense::click())
                        .on_hover_text(file.display().to_string())
                        .clicked()
                    {
                        *action = Some(Command::File(file.clone()));
                    }
                }
            }
        }
    }
}

fn projects(
    ui: &mut Ui,
    lang: Language,
    session: &Session,
    selected: Option<&Path>,
    active_file: Option<&Path>,
    action: &mut Option<Command>,
) {
    ui.spacing_mut().item_spacing.y = 0.;
    if session.projects.is_empty() {
        ui.add_space(8.);
        ui.vertical_centered(|ui| {
            let palette = crate::theme::current(ui).explorer;
            let (bg, fg) = (palette.button, palette.button_text);
            let button = egui::Button::new(
                egui::RichText::new(lang.text("Open project", "Открыть проект")).color(fg),
            )
            .fill(bg)
            .corner_radius(5)
            .min_size(vec2(ui.available_width().min(160.), 28.));
            if ui.add(button).clicked() {
                *action = Some(Command::Open);
            }
        });
    }
    for (index, project) in session.projects.iter().enumerate() {
        if index > 0 {
            ui.separator();
        }
        if section(
            ui,
            ("project", &project.path),
            &project.name(),
            selected == Some(project.path.as_path()),
            |ui| {
                let size = crate::theme::explorer_font(ui).font_size;
                for font in ui.style_mut().text_styles.values_mut() {
                    font.size = size;
                }
                tree(ui, &project.path, active_file, action);
            },
        ) {
            *action = Some(Command::SelectProject(project.path.clone()));
        }
    }
}

fn footer(ui: &mut Ui, lang: Language) {
    ui.spacing_mut().item_spacing.y = 0.;
    ui.separator();
    section(
        ui,
        "outline",
        lang.text("Outline", "Структура"),
        false,
        |ui| {
            ui.weak(lang.text("No symbols", "Нет символов"));
        },
    );
    ui.separator();
    section(
        ui,
        "timeline",
        lang.text("Timeline", "История"),
        false,
        |ui| {
            ui.weak(lang.text("No entries", "Нет записей"));
        },
    );
}

pub fn show(
    ui: &mut Ui,
    lang: Language,
    session: &Session,
    selected: Option<&Path>,
    active_file: Option<&Path>,
    action: &mut Option<Command>,
    width: f32,
) -> f32 {
    let palette = crate::theme::current(ui).explorer;
    egui::Panel::left("projects")
        .resizable(true)
        .default_size(width)
        .min_size(150.)
        .max_size(ui.available_width() * 0.55)
        .frame(
            egui::Frame::NONE
                .fill(ui.visuals().panel_fill)
                .inner_margin(2),
        )
        .show(ui, |ui| {
            egui::Frame::NONE
                .fill(palette.background)
                .corner_radius(7)
                .inner_margin(6)
                .show(ui, |ui| {
                    let size = crate::theme::explorer_font(ui).section_font_size;
                    ui.visuals_mut().override_text_color = Some(palette.text);
                    for font in ui.style_mut().text_styles.values_mut() {
                        font.size = size;
                    }
                    ui.set_min_size(ui.available_size());
                    header(ui, lang, session, action);
                    egui::Panel::bottom("explore_footer")
                        .show_separator_line(false)
                        .frame(egui::Frame::NONE)
                        .resizable(false)
                        .show(ui, |ui| footer(ui, lang));
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            projects(ui, lang, session, selected, active_file, action)
                        });
                });
        })
        .response
        .rect
        .width()
}
