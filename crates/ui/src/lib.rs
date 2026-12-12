mod explorer;
mod language;
pub mod menu;
mod panels;
mod platform;
pub mod tabs;
pub mod theme;
use eframe::egui;
pub use language::Language;
pub use panels::Panels;

pub fn install(
    ctx: &egui::Context,
    lang: Language,
    theme: theme::Theme,
    mode: egui::ThemePreference,
) {
    platform::install(ctx, theme, mode);
    #[cfg(target_os = "macos")]
    menu::install(ctx, lang);
    #[cfg(not(target_os = "macos"))]
    let _ = lang;
}

pub fn status(ui: &mut egui::Ui, lang: Language) {
    let chrome = egui::Frame::NONE.fill(ui.visuals().panel_fill);
    egui::Panel::bottom("status")
        .resizable(false)
        .frame(chrome.inner_margin(egui::Margin::symmetric(12, 5)))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(lang.text("UTF-8 · Text editor", "UTF-8 · Текстовый редактор"))
                    .small()
                    .weak(),
            );
        });
}

pub fn options(size: [f32; 2]) -> Result<eframe::NativeOptions, Box<dyn std::error::Error>> {
    let viewport = egui::ViewportBuilder::default()
        .with_icon(eframe::icon_data::from_png_bytes(platform::ICON)?)
        .with_decorations(true)
        .with_min_inner_size([600., 360.])
        .with_inner_size(size);
    #[cfg(target_os = "macos")]
    let viewport = viewport
        .with_title_shown(false)
        .with_titlebar_shown(false)
        .with_fullsize_content_view(true);
    #[cfg(not(target_os = "macos"))]
    let viewport = viewport.with_title("");
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    Ok(options)
}
