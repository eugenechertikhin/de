use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

use ui::Language;
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub settings: Settings,
    pub window: WindowSize,
    pub panels: Panels,
    pub editor: Editor,
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: Language,
    pub theme: Mode,
    pub autosave: bool,
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Light,
    Dark,
    #[default]
    #[serde(other)]
    Auto,
}

impl From<Mode> for eframe::egui::ThemePreference {
    fn from(mode: Mode) -> Self {
        match mode {
            Mode::Auto => Self::System,
            Mode::Light => Self::Light,
            Mode::Dark => Self::Dark,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowSize {
    pub width: f32,
    pub height: f32,
}
impl Default for WindowSize {
    fn default() -> Self {
        Self {
            width: 1080.,
            height: 720.,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Panels {
    pub left_visible: bool,
    pub left_width: f32,
    pub right_visible: bool,
    pub right_width: f32,
    pub bottom_visible: bool,
    pub bottom_height: f32,
    pub bottom_active_tab: bottom_panel::Tab,
    pub bottom_expanded: bool,
}
impl Default for Panels {
    fn default() -> Self {
        Self {
            left_visible: true,
            left_width: 248.,
            right_visible: false,
            right_width: 248.,
            bottom_visible: false,
            bottom_height: 180.,
            bottom_active_tab: bottom_panel::Tab::Log,
            bottom_expanded: false,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Editor {
    pub line_numbers: bool,
}
impl Default for Editor {
    fn default() -> Self {
        Self { line_numbers: true }
    }
}

fn theme_defaults() -> toml::Value {
    let mut theme: toml::Value =
        toml::from_str(include_str!("../../../assets/theme.toml")).expect("theme.toml");
    if !cfg!(target_os = "macos") {
        theme["window"]["font_size"] = 14.0.into();
        theme["editor"]["font_size"] = 14.0.into();
        theme["explorer"]["font_size"] = 13.5.into();
        theme["explorer"]["section_font_size"] = 12.5.into();
        let colors = if cfg!(windows) {
            [("#F3F3F3", "#0067C0"), ("#202020", "#60CDFF")]
        } else {
            [("#F5F6F8", "#2463AD"), ("#24272D", "#82B7FA")]
        };
        for ((name, alpha), (background, accent)) in
            [("light", "38"), ("dark", "61")].into_iter().zip(colors)
        {
            let palette = &mut theme[name];
            palette["window"]["background"] = background.into();
            palette["tabs"]["background"] = background.into();
            palette["panels"]["right"] = background.into();
            palette["window"]["accent"] = accent.into();
            palette["editor"]["cursor"] = accent.into();
            for section in ["window", "editor"] {
                palette[section]["selection"] = format!("{accent}{alpha}").into();
            }
        }
    }
    theme
}

// Восстанавливаем каждый параметр отдельно, сохраняя остальные значения.
fn normalize(key: &str, value: &mut toml::Value, default: &toml::Value) {
    use toml::Value;
    let valid = match (&mut *value, default) {
        (Value::Table(actual), Value::Table(defaults)) => {
            for (k, d) in defaults {
                if let Some(v) = actual.get_mut(k) {
                    normalize(k, v, d);
                } else {
                    actual.insert(k.clone(), d.clone());
                }
            }
            true
        }
        (Value::Boolean(_), Value::Boolean(_)) => true,
        (Value::String(s), Value::String(_)) => match key {
            "language" => matches!(s.as_str(), "auto" | "ru" | "en"),
            "theme" => matches!(s.as_str(), "auto" | "light" | "dark"),
            "bottom_active_tab" => matches!(s.as_str(), "log" | "terminal" | "ports"),
            _ => {
                matches!(s.len(), 7 | 9)
                    && s.starts_with('#')
                    && s.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
            }
        },
        (v, Value::Float(_)) => {
            let range = match key {
                "width" => 600.0..=32768.0,
                "height" => 360.0..=32768.0,
                "left_width" => 150.0..=32768.0,
                "right_width" => 120.0..=32768.0,
                "bottom_height" => 72.0..=32768.0,
                _ => 6.0..=96.0,
            };
            v.as_float()
                .or_else(|| v.as_integer().map(|i| i as f64))
                .is_some_and(|n| range.contains(&n))
        }
        _ => false,
    };
    if !valid {
        *value = default.clone();
    }
}

fn read_options(path: &Path, defaults: toml::Value) -> io::Result<toml::Value> {
    let input = match fs::read_to_string(path) {
        Ok(s) => match toml::from_str::<toml::Value>(&s) {
            Ok(v) => Some(v),
            Err(_) => {
                // Не теряем исходник при синтаксической ошибке.
                let mut backup = tempfile::Builder::new()
                    .prefix("invalid-")
                    .suffix(".toml.bak")
                    .tempfile_in(path.parent().unwrap())?;
                backup.write_all(s.as_bytes())?;
                backup.keep()?;
                None
            }
        },
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    let mut values = input.clone().unwrap_or_else(|| defaults.clone());
    normalize("", &mut values, &defaults);
    if input.as_ref() != Some(&values) {
        save(path, &values)?;
    }
    Ok(values)
}

fn config_values(dir: &Path) -> io::Result<toml::Value> {
    let defaults = toml::Value::try_from(Config::default()).map_err(io::Error::other)?;
    read_options(&dir.join("config.toml"), defaults)
}

pub fn settings(dir: &Path) -> io::Result<(Config, ui::theme::Theme)> {
    let old = dir.join("de.toml");
    let path = dir.join("config.toml");
    if !path.try_exists()? && old.try_exists()? {
        fs::rename(&old, &path)?;
    }
    let config = config_values(dir)?.try_into().map_err(io::Error::other)?;
    let theme = read_options(&dir.join("theme.toml"), theme_defaults())?
        .try_into()
        .map_err(io::Error::other)?;
    Ok((config, theme))
}

// Обновляем только настройки, которые пользователь изменяет через интерфейс.
pub fn store_layout(dir: &Path, size: WindowSize, panels: Panels) -> io::Result<()> {
    let path = dir.join("config.toml");
    let mut value = config_values(dir)?;
    value["window"] = toml::Value::try_from(size).map_err(io::Error::other)?;
    value["panels"] = toml::Value::try_from(panels).map_err(io::Error::other)?;
    save(&path, &value)
}

pub fn store_autosave(dir: &Path, enabled: bool) -> io::Result<()> {
    let path = dir.join("config.toml");
    let mut value = config_values(dir)?;
    value["settings"]["autosave"] = enabled.into();
    save(&path, &value)
}

pub fn load<T: serde::de::DeserializeOwned + Default + Serialize>(path: &Path) -> io::Result<T> {
    match fs::read_to_string(path) {
        Ok(s) => toml::from_str(&s).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let value = T::default();
            save(path, &value)?;
            Ok(value)
        }
        Err(e) => Err(e),
    }
}

pub fn save(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let mut temp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    temp.write_all(
        toml::to_string_pretty(value)
            .map_err(io::Error::other)?
            .as_bytes(),
    )?;
    temp.as_file().sync_all()?;
    temp.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use project::{Project, Session};
    #[test]
    fn unknown_language_defaults_to_auto() {
        let c: Config = toml::from_str("[settings]\nlanguage='invalid'").unwrap();
        assert_eq!(c.settings.language, Language::Auto);
    }
    #[test]
    fn session_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("recent.toml");
        let mut s: Session = load(&path).unwrap();
        s.projects.push(Project {
            path: "проект".into(),
            files: vec!["main.rs".into()],
            windows: vec!["terminal".into()],
        });
        s.recent.push("проект".into());
        save(&path, &s).unwrap();
        assert_eq!(load::<Session>(&path).unwrap(), s);
    }

    #[test]
    fn autosave_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let mut config: Config = load(&path).unwrap();
        assert!(!config.settings.autosave);
        config.settings.autosave = true;
        save(&path, &config).unwrap();
        assert!(load::<Config>(&path).unwrap().settings.autosave);
    }

    #[test]
    fn first_launch_separates_settings_and_fonts() {
        let dir = tempfile::tempdir().unwrap();
        let (config, theme) = settings(dir.path()).unwrap();
        assert_eq!(config.settings.theme, Mode::Auto);
        assert_eq!(config.panels, Panels::default());
        assert!(config.editor.line_numbers);
        let text = fs::read_to_string(dir.path().join("config.toml")).unwrap();
        assert!(!text.contains("font_size"));
        assert!(!text.contains('#'));
        assert!(theme.editor.font_size > 0.);
        assert_eq!(theme.light.editor.background, eframe::egui::Color32::WHITE);
        assert_ne!(theme.light.window.background, theme.dark.window.background);
        assert!(dir.path().join("theme.toml").is_file());
    }

    #[test]
    fn migrate_once_and_prefer_existing_config() {
        let dir = tempfile::tempdir().unwrap();
        let old = dir.path().join("de.toml");
        fs::write(&old, "[settings]\nlanguage='ru'\nautosave=true").unwrap();
        let (config, _) = settings(dir.path()).unwrap();
        assert!(config.settings.autosave);
        assert_eq!(config.settings.language, Language::Ru);
        assert!(!old.exists());
        fs::write(&old, "[settings]\nlanguage='en'").unwrap();
        assert_eq!(
            settings(dir.path()).unwrap().0.settings.language,
            Language::Ru
        );
        assert!(old.exists());
    }

    #[test]
    fn invalid_options_fall_back_individually() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("config.toml"),"[settings]\ntheme='dark'\nlanguage=7\nautosave='yes'\n[window]\nwidth=1200\nheight=-1\n[editor]\nline_numbers=false\n[panels]\nbottom_active_tab='unknown'").unwrap();
        fs::write(dir.path().join("theme.toml"),"[editor]\nfont_size=16\n[explorer]\nfont_size=nan\n[light.editor]\nbackground='#123456'\ntext='oops'\nselection='#11223380'").unwrap();
        let (c, t) = settings(dir.path()).unwrap();
        assert_eq!(c.settings.theme, Mode::Dark);
        assert_eq!(c.settings.language, Language::Auto);
        assert!(!c.settings.autosave);
        assert!(!c.editor.line_numbers);
        assert_eq!(c.window.width, 1200.);
        assert_eq!(c.window.height, 720.);
        assert_eq!(c.panels.bottom_active_tab, bottom_panel::Tab::Log);
        assert_eq!(t.editor.font_size, 16.);
        assert!(t.explorer.font_size.is_finite());
        assert_eq!(
            t.light.editor.background,
            eframe::egui::Color32::from_rgb(18, 52, 86)
        );
        assert_eq!(t.light.editor.text, eframe::egui::Color32::BLACK);
        assert_eq!(t.light.editor.selection.a(), 128);
    }

    #[test]
    fn layout_and_autosave_survive_restart() {
        let dir = tempfile::tempdir().unwrap();
        settings(dir.path()).unwrap();
        let size = WindowSize {
            width: 1400.,
            height: 900.,
        };
        let panels = Panels {
            left_visible: false,
            right_visible: true,
            right_width: 325.,
            bottom_visible: true,
            bottom_expanded: true,
            bottom_height: 275.,
            bottom_active_tab: bottom_panel::Tab::Ports,
            ..Default::default()
        };
        store_layout(dir.path(), size, panels).unwrap();
        store_autosave(dir.path(), true).unwrap();
        let (c, _) = settings(dir.path()).unwrap();
        assert!(c.settings.autosave);
        let w = crate::window::Window::restored(&c);
        assert_eq!(w.size, size);
        assert_eq!(w.layout(), panels);
    }

    #[test]
    fn broken_toml_keeps_original() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("config.toml"), "[bad").unwrap();
        settings(dir.path()).unwrap();
        let backup = fs::read_dir(dir.path())
            .unwrap()
            .flatten()
            .find(|e| e.path().extension().is_some_and(|s| s == "bak"))
            .unwrap();
        assert_eq!(fs::read_to_string(backup.path()).unwrap(), "[bad");
    }

    #[test]
    fn runtime_update_restores_missing_settings() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("config.toml"),
            "[window]\nwidth=1100\n[editor]\nline_numbers=false",
        )
        .unwrap();
        store_autosave(dir.path(), true).unwrap();
        let (config, _) = settings(dir.path()).unwrap();
        assert!(config.settings.autosave);
        assert_eq!(config.window.width, 1100.);
        assert!(!config.editor.line_numbers);
    }
}
