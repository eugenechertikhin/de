use super::*;
use objc2::{
    ClassType, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained, sel,
};
use objc2_app_kit::{NSApplication, NSEventModifierFlags as Flags, NSMenu, NSMenuItem};
use objc2_foundation::{NSObject, NSString};
use std::{cell::RefCell, collections::VecDeque};

struct State {
    ctx: egui::Context,
    target: Retained<Handler>,
    file: Retained<NSMenu>,
    commands: Vec<Command>,
    queue: VecDeque<Command>,
}

thread_local! {static STATE:RefCell<Option<State>>=const{RefCell::new(None)};}

define_class!(
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[name = "DEFileMenuHandler"]
    struct Handler;
    impl Handler {
        #[unsafe(method(deInvoke:))]
        fn invoke(&self, sender:&NSMenuItem) {
            STATE.with_borrow_mut(|state|{
                if let Some(s)=state && let Some(cmd)=s.commands.get(sender.tag() as usize){
                    s.queue.push_back(cmd.clone());
                    s.ctx.request_repaint_of(egui::ViewportId::ROOT);
                }
            });
        }
    }
);

pub fn take() -> Option<Command> {
    STATE.with_borrow_mut(|s| s.as_mut()?.queue.pop_front())
}

fn submenu(m: MainThreadMarker, parent: &NSMenu, title: &str) -> Retained<NSMenu> {
    let menu = NSMenu::new(m);
    let item = NSMenuItem::new(m);
    let name = NSString::from_str(title);
    item.setTitle(&name);
    menu.setTitle(&name);
    item.setSubmenu(Some(&menu));
    parent.addItem(&item);
    menu
}

pub fn install(ctx: &egui::Context, lang: Language) {
    let m = MainThreadMarker::new().unwrap();
    let bar = NSApplication::sharedApplication(m).mainMenu().unwrap();
    let [title, rest @ ..] = titles(lang);
    let file = submenu(m, &bar, title);
    for name in rest {
        submenu(m, &bar, name);
    }
    // NSObject.new создаёт экземпляр без дополнительных полей.
    let target = unsafe { msg_send![Handler::class(), new] };
    STATE.with_borrow_mut(|s| {
        *s = Some(State {
            ctx: ctx.clone(),
            target,
            file,
            commands: vec![],
            queue: VecDeque::new(),
        })
    });
}

fn bind(state: &mut State, item: &NSMenuItem, command: Command) {
    item.setTag(state.commands.len() as isize);
    state.commands.push(command);
    // STATE удерживает получателя, сигнатура deInvoke: соответствует NSMenuItem.
    unsafe {
        item.setTarget(Some(&state.target));
        item.setAction(Some(sel!(deInvoke:)));
    }
}

pub fn update(lang: Language, recent: &[PathBuf], autosave: bool) {
    let m = MainThreadMarker::new().unwrap();
    STATE.with_borrow_mut(|state| {
        let s = state.as_mut().unwrap();
        s.file.removeAllItems();
        s.commands.clear();
        for entry in entries(lang) {
            let cmd = entry.command;
            if matches!(cmd, Command::New | Command::Close) {
                s.file.addItem(&NSMenuItem::separatorItem(m));
            }
            let item = NSMenuItem::new(m);
            item.setTitle(&NSString::from_str(entry.title));
            if let Some(key) = entry.key {
                item.setKeyEquivalent(&NSString::from_str(&key.name().to_lowercase()));
                let mut flags = Flags::Command;
                if entry.shift {
                    flags |= Flags::Shift;
                }
                if cmd == Command::CloseWindow {
                    flags |= Flags::Control;
                }
                item.setKeyEquivalentModifierMask(flags);
            }
            if cmd == Command::Autosave {
                item.setState(autosave as isize);
            }
            if cmd == Command::Quit
                && let Some(app) = NSApplication::sharedApplication(m)
                    .mainMenu()
                    .and_then(|b| b.itemAtIndex(0))
                    .and_then(|i| i.submenu())
            {
                for n in 0..app.numberOfItems() {
                    if let Some(quit) = app.itemAtIndex(n)
                        && quit.keyEquivalent().to_string() == "q"
                    {
                        bind(s, &quit, Command::Quit);
                    }
                }
            }
            bind(s, &item, cmd.clone());
            s.file.addItem(&item);
            if cmd == Command::Open {
                let sub = submenu(m, &s.file, lang.text("Open recent", "Открыть недавние"));
                for path in recent {
                    let child = NSMenuItem::new(m);
                    child.setTitle(&NSString::from_str(&path.to_string_lossy()));
                    bind(s, &child, Command::Recent(path.clone()));
                    sub.addItem(&child);
                }
            }
        }
    });
}
