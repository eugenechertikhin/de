use eframe::egui::{self, Color32};
use serde::{Deserialize, Deserializer};

#[derive(Clone, Copy, Deserialize)]
pub struct Theme {
    pub window: Font,
    pub editor: Font,
    pub explorer: ExplorerFont,
    pub light: Palette,
    pub dark: Palette,
}

#[derive(Clone, Copy, Deserialize)]
pub struct Font {
    pub font_size: f32,
}

#[derive(Clone, Copy, Deserialize)]
pub struct ExplorerFont {
    pub font_size: f32,
    pub section_font_size: f32,
    pub title_font_size: f32,
}

fn color<'de, D: Deserializer<'de>>(d: D) -> Result<Color32, D::Error> {
    let text = String::deserialize(d)?;
    Color32::from_hex(&text)
        .map_err(|_| serde::de::Error::custom("Invalid color / Некорректный цвет"))
}

macro_rules! colors {
    ($name:ident { $($field:ident),+ }) => {
        #[derive(Clone,Copy,Deserialize)]
        pub struct $name {
            $(#[serde(deserialize_with="color")] pub $field:Color32,)+
        }
    };
}
colors!(Window {
    background,
    text,
    muted,
    separator,
    accent,
    selection,
    hover
});
colors!(Editor {
    background,
    text,
    line_numbers,
    separator,
    selection,
    cursor
});
colors!(Explorer {
    background,
    text,
    active_project,
    active_file,
    button,
    button_text
});
colors!(Tabs {
    background,
    active,
    text,
    active_text,
    indicator,
    separator
});
colors!(Panels {
    bottom,
    right,
    icons
});
colors!(Menu {
    background,
    text,
    button,
    hover
});

#[derive(Clone, Copy, Deserialize)]
pub struct Palette {
    pub window: Window,
    pub editor: Editor,
    pub explorer: Explorer,
    pub tabs: Tabs,
    pub panels: Panels,
    pub menu: Menu,
}

impl Theme {
    pub fn palette(&self, dark: bool) -> Palette {
        if dark { self.dark } else { self.light }
    }
}

pub(crate) fn install(ctx: &egui::Context, theme: Theme) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("appearance"), theme));
}

fn theme(ui: &egui::Ui) -> Theme {
    ui.ctx()
        .data(|d| d.get_temp(egui::Id::unique("appearance")))
        .expect("Theme must be installed before rendering")
}

pub fn current(ui: &egui::Ui) -> Palette {
    theme(ui).palette(ui.visuals().dark_mode)
}

pub(crate) fn explorer_font(ui: &egui::Ui) -> ExplorerFont {
    theme(ui).explorer
}
