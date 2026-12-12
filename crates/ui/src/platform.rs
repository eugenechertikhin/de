use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontId, TextStyle};

pub const ICON: &[u8] = include_bytes!("../../../assets/icon.png");

#[cfg(target_os = "macos")]
fn install_dock_icon() {
    use objc2::{AnyThread, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::NSData;
    let mtm = MainThreadMarker::new().expect("AppKit requires the main thread");
    if let Some(image) = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(ICON)) {
        // Вызываем на главном потоке с загруженным изображением, не передаём nil.
        unsafe { NSApplication::sharedApplication(mtm).setApplicationIconImage(Some(&image)) };
    }
}

fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    #[cfg(target_os = "macos")]
    let root = std::path::PathBuf::from("/System/Library/Fonts");
    #[cfg(target_os = "macos")]
    let files = ["SFNS.ttf", "SFNSMono.ttf"];

    #[cfg(windows)]
    let root =
        std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or_default()).join("Fonts");
    #[cfg(windows)]
    let files = ["segoeui.ttf", "consola.ttf"];

    #[cfg(not(any(target_os = "macos", windows)))]
    let root = std::path::PathBuf::from("/usr/share/fonts/truetype");
    #[cfg(not(any(target_os = "macos", windows)))]
    let files = ["noto/NotoSans-Regular.ttf", "dejavu/DejaVuSansMono.ttf"];

    for (family, file) in [FontFamily::Proportional, FontFamily::Monospace]
        .into_iter()
        .zip(files)
    {
        if let Ok(data) = std::fs::read(root.join(file)) {
            fonts
                .font_data
                .insert(file.into(), FontData::from_owned(data).into());
            fonts
                .families
                .entry(family)
                .or_default()
                .insert(0, file.into());
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let mut bold = fonts.families[&FontFamily::Proportional].clone();
        #[cfg(windows)]
        let bold_file = "segoeuib.ttf";
        #[cfg(not(any(windows, target_os = "macos")))]
        let bold_file = "noto/NotoSans-Bold.ttf";
        if let Ok(data) = std::fs::read(root.join(bold_file)) {
            fonts
                .font_data
                .insert(bold_file.into(), FontData::from_owned(data).into());
            bold.insert(0, bold_file.into());
        }
        fonts.families.insert(FontFamily::Name("bold".into()), bold);
    }
    fonts
}

pub fn install(ctx: &egui::Context, theme: crate::theme::Theme, mode: egui::ThemePreference) {
    #[cfg(target_os = "macos")]
    install_dock_icon();
    egui_extras::install_image_loaders(ctx);
    ctx.set_theme(mode);
    crate::theme::install(ctx, theme);
    ctx.set_fonts(fonts());
    ctx.all_styles_mut(|style| {
        for kind in [TextStyle::Body, TextStyle::Button] {
            style
                .text_styles
                .insert(kind, FontId::proportional(theme.window.font_size));
        }
        style.text_styles.insert(
            TextStyle::Small,
            FontId::proportional(theme.window.font_size - 1.),
        );
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::monospace(theme.editor.font_size),
        );
        style.spacing.item_spacing = egui::vec2(6., 6.);
        style.spacing.button_padding = egui::vec2(8., 4.);
        let v = &mut style.visuals;
        let palette = theme.palette(v.dark_mode);
        let w = palette.window;
        let menu = palette.menu;
        v.panel_fill = w.background;
        v.window_fill = menu.background;
        v.extreme_bg_color = menu.background;
        v.weak_text_color = Some(w.muted);
        v.widgets.noninteractive.fg_stroke.color = w.text;
        v.widgets.noninteractive.bg_stroke.color = w.separator;
        v.window_stroke.color = w.separator;
        v.selection.bg_fill = w.selection;
        v.selection.stroke.color = w.accent;
        v.hyperlink_color = w.accent;
        v.widgets.inactive.bg_fill = menu.button;
        v.widgets.inactive.weak_bg_fill = menu.button;
        v.widgets.hovered.bg_fill = menu.hover;
        v.widgets.hovered.weak_bg_fill = w.hover;
        v.widgets.open.weak_bg_fill = w.hover;
        v.widgets.open.bg_fill = menu.hover;
        v.widgets.active.bg_fill = menu.hover;
        v.widgets.active.weak_bg_fill = menu.hover;
        let radius = if cfg!(target_os = "macos") {
            6
        } else if cfg!(windows) {
            4
        } else {
            3
        };
        v.menu_corner_radius = egui::CornerRadius::same(radius);
        for widget in [
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            widget.corner_radius = radius.into();
            widget.fg_stroke.color = menu.text;
            widget.bg_stroke.color = w.separator;
            widget.expansion = 0.;
        }
    });
}

pub fn heading(title: &str) -> egui::RichText {
    let text = egui::RichText::new(title).strong();
    #[cfg(target_os = "macos")]
    let text = text.variation(b"wght", 650.);
    #[cfg(not(target_os = "macos"))]
    let text = text.family(egui::FontFamily::Name("bold".into()));
    text
}
