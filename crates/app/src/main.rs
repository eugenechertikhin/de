mod config;
mod instance;
mod window;
use config::Config;
use eframe::egui::{self, ViewportCommand, ViewportId};
use project::Session;
use std::{collections::BTreeMap, io, path::PathBuf, sync::mpsc};
use ui::{
    Language,
    menu::{self, Command},
};
use window::Window;

struct App {
    lang: Language,
    config: Config,
    dir: PathBuf,
    windows: BTreeMap<u64, Window>,
    focused: u64,
    next: u64,
    recent: Vec<PathBuf>,
    viewport: egui::ViewportBuilder,
    show: mpsc::Receiver<()>,
    closing: bool,
    quitting: bool,
}

impl App {
    fn store_layout(&mut self, id: u64) -> io::Result<()> {
        if let Some(window) = self.windows.get(&id) {
            let panels = window.layout();
            if panels != self.config.panels || window.size != self.config.window {
                config::store_layout(&self.dir, window.size, panels)?;
                self.config.window = window.size;
                self.config.panels = panels;
            }
        }
        Ok(())
    }

    fn persist(&self) -> io::Result<()> {
        let mut session = Session {
            recent: self.recent.clone(),
            ..Default::default()
        };
        for window in self.windows.values() {
            for project in &window.session.projects {
                let mut copy = project.clone();
                copy.files = window
                    .tabs
                    .paths()
                    .filter_map(|p| p.strip_prefix(&project.path).ok().map(PathBuf::from))
                    .collect();
                if let Some(previous) = session.projects.iter_mut().find(|p| p.path == copy.path) {
                    for file in copy.files {
                        if !previous.files.contains(&file) {
                            previous.files.push(file);
                        }
                    }
                } else {
                    session.projects.push(copy);
                }
            }
        }
        config::save(&self.dir.join("recent.toml"), &session)
    }

    fn open_window(&mut self, ctx: &egui::Context) {
        let id = if self.windows.contains_key(&0) {
            let id = self.next;
            self.next += 1;
            id
        } else {
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            0
        };
        let mut window = Window::restored(&self.config);
        window.set_recent(&self.recent);
        self.windows.insert(id, window);
        self.focused = id;
        ctx.request_repaint();
    }

    fn dispatch(&mut self, ctx: &egui::Context, id: u64, cmd: Command) -> io::Result<()> {
        let lang = self.lang;
        let autosave = self.config.settings.autosave;
        match cmd {
            Command::Window => {
                if autosave && let Some(current) = self.windows.get_mut(&id) {
                    current.tabs.autosave()?;
                }
                self.open_window(ctx);
            }
            Command::Quit => {
                for window in self.windows.values_mut() {
                    if !window.confirm_all(lang)? {
                        return Ok(());
                    }
                }
                self.persist()?;
                self.store_layout(self.focused)?;
                self.quitting = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            Command::CloseWindow => {
                if let Some(window) = self.windows.get_mut(&id)
                    && window.confirm_all(lang)?
                {
                    self.store_layout(id)?;
                    self.windows.remove(&id);
                    if id == 0 {
                        ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                    }
                    self.focused = self.windows.keys().next().copied().unwrap_or(0);
                    self.persist()?;
                }
            }
            Command::Autosave => {
                self.config.settings.autosave = !autosave;
                if let Err(e) = config::store_autosave(&self.dir, !autosave) {
                    self.config.settings.autosave = autosave;
                    return Err(e);
                }
                menu::update(lang, &self.recent, !autosave);
            }
            cmd => {
                if self.windows.is_empty()
                    && matches!(cmd, Command::New | Command::Open | Command::Recent(_))
                {
                    self.open_window(ctx);
                    if cmd == Command::New {
                        return Ok(());
                    }
                }
                let Some(window) = self.windows.get_mut(&id) else {
                    return Ok(());
                };
                let record = !matches!(
                    cmd,
                    Command::SelectProject(_) | Command::SelectTab(_) | Command::New
                );
                window.execute(cmd, lang, autosave)?;
                if window.session.recent != self.recent {
                    self.recent.clone_from(&window.session.recent);
                    for window in self.windows.values_mut() {
                        window.set_recent(&self.recent);
                    }
                    menu::update(lang, &self.recent, autosave);
                }
                if record {
                    self.persist()?;
                }
            }
        }
        Ok(())
    }

    fn run(&mut self, ctx: &egui::Context, id: u64, cmd: Command) {
        if let Err(e) = self.dispatch(ctx, id, cmd) {
            report(self.lang, e);
        }
        ctx.request_repaint();
    }
}

fn report(lang: Language, error: io::Error) {
    let message = match error.kind() {
        io::ErrorKind::ResourceBusy => lang.text(
            "File changed on disk. Use Save as.",
            "Файл изменён на диске. Используйте «Сохранить как».",
        ),
        io::ErrorKind::AlreadyExists => lang.text(
            "File is open in another tab.",
            "Файл открыт в другой вкладке.",
        ),
        _ => lang.text("Operation failed", "Не удалось выполнить операцию"),
    };
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title(message)
        .set_description(error.to_string())
        .show();
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        if !self.quitting
            && input.viewport_id == ViewportId::ROOT
            && input.viewport().close_requested()
        {
            self.closing = true;
            input
                .viewports
                .get_mut(&ViewportId::ROOT)
                .unwrap()
                .events
                .retain(|event| !matches!(event, egui::ViewportEvent::Close));
        }
    }
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.quitting {
            return;
        }
        if self.show.try_recv().is_ok() && !self.windows.contains_key(&0) {
            self.open_window(ctx);
        }
        if std::mem::take(&mut self.closing) {
            self.run(ctx, 0, Command::CloseWindow);
        }
        if let Some(cmd) = menu::take() {
            self.run(ctx, self.focused, cmd);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let mut commands = vec![];
        let mut focused = None;
        for (&id, window) in &mut self.windows {
            let mut render = |ui: &mut egui::Ui| {
                if ui.input(|i| i.focused) {
                    focused = Some(id);
                }
                if id != 0 && ui.input(|i| i.viewport().close_requested()) {
                    ui.ctx().send_viewport_cmd(ViewportCommand::CancelClose);
                    commands.push((id, Command::CloseWindow));
                } else if let Some(cmd) = window.show(ui, self.lang, &self.config) {
                    commands.push((id, cmd));
                }
            };
            if id == 0 {
                render(ui);
            } else {
                ctx.show_viewport_immediate(
                    ViewportId::from_hash_of(("editor", id)),
                    self.viewport.clone(),
                    |ui, _| render(ui),
                );
            }
        }
        if let Some(id) = focused
            && id != self.focused
        {
            if self.config.settings.autosave
                && let Some(previous) = self.windows.get_mut(&self.focused)
                && let Err(e) = previous.tabs.autosave()
            {
                report(self.lang, e);
            }
            self.focused = id;
        }
        for (id, cmd) in commands {
            self.run(&ctx, id, cmd);
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::home_dir()
        .ok_or("Home directory unavailable / Домашний каталог недоступен")?
        .join(".de");
    let Some(listener) = instance::acquire(&dir)? else {
        return Ok(());
    };
    let (config, theme) = config::settings(&dir)?;
    let session: Session = config::load(&dir.join("recent.toml"))?;
    let lang = config
        .settings
        .language
        .resolve(sys_locale::get_locale().as_deref());
    let name = lang.text("Developer Editor", "Редактор Разработчика");
    let options = ui::options([config.window.width, config.window.height])?;
    let viewport = options.viewport.clone();
    let recent = session.recent.clone();
    let mut window = Window::restored(&config);
    window.session = session;
    for project in &window.session.projects {
        for file in &project.files {
            let path = project.path.join(file);
            if path.is_file() && path.starts_with(&project.path) {
                let _ = window.tabs.open(&path);
            }
        }
    }
    eframe::run_native(
        name,
        options,
        Box::new(move |cc| {
            ui::install(&cc.egui_ctx, lang, theme, config.settings.theme.into());
            menu::update(lang, &recent, config.settings.autosave);
            let (tx, show) = mpsc::channel();
            instance::listen(listener, cc.egui_ctx.clone(), tx);
            Ok(Box::new(App {
                lang,
                config,
                dir,
                windows: BTreeMap::from([(0, window)]),
                focused: 0,
                next: 1,
                recent,
                viewport,
                show,
                closing: false,
                quitting: false,
            }))
        }),
    )?;
    Ok(())
}
