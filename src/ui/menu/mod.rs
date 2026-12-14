//! The command menu behind Esc, and the list of shortcuts behind F1.

mod help;
mod page;
mod panel;

use eframe::egui::{self, Key, ViewportCommand};

use crate::app::{App, Screen};
use crate::system::i18n::tr;
use crate::system::store::Config;

pub use page::Page;

/// What choosing an item does.
#[derive(Clone, PartialEq, Debug)]
enum Command {
    Open(Page),
    Choose(Page, String),
    TogglePunctuation,
    ToggleKeyboard,
    ShowStats,
    ShowHelp,
    Quit,
}

struct Item {
    label: String,
    value: String,
    command: Command,
}

pub struct Menu {
    pub page: Page,
    pub query: String,
    pub at: usize,
    top: usize,
    /// Opened from the first page, so that's where it returns to.
    from_root: bool,
    /// The settings to return to when a preview is cancelled.
    before: Config,
}

impl Menu {
    pub fn root(config: &Config) -> Self {
        Menu::on(Page::Root, config)
    }

    fn on(page: Page, config: &Config) -> Self {
        let before = config.clone();
        Menu { page, query: String::new(), at: 0, top: 0, from_root: false, before }
    }

    pub fn type_char(&mut self, ch: char) {
        if !ch.is_control() && !(ch == ' ' && self.query.is_empty()) {
            self.query.push(ch);
            (self.at, self.top) = (0, 0);
        }
    }

    /// Moves through `count` items. Returns whether the key was for that.
    fn step(&mut self, key: Key, count: usize) -> bool {
        let last = count.saturating_sub(1);
        self.at = match key {
            Key::ArrowDown | Key::Tab if self.at >= last => 0,
            Key::ArrowDown | Key::Tab => self.at + 1,
            Key::ArrowUp if self.at == 0 => last,
            Key::ArrowUp => self.at - 1,
            Key::PageDown => (self.at + 8).min(last),
            Key::PageUp => self.at.saturating_sub(8),
            Key::Home => 0,
            Key::End => last,
            _ => return false,
        };
        true
    }
}

/// Lowercase without accents, so "theme" finds "thème".
fn fold(text: &str) -> String {
    let plain = |ch: char| match ch {
        'à' | 'â' => 'a',
        'ç' => 'c',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' => 'i',
        'ñ' => 'n',
        'ô' => 'o',
        'ù' | 'û' => 'u',
        ch => ch,
    };
    text.to_lowercase().chars().map(plain).collect()
}

impl App {
    /// Goes straight to a setting, without the first page.
    pub fn open_picker(&mut self, page: Page) {
        let mut menu = Menu::on(page, &self.store.config);
        menu.at = self.items(&menu).iter().position(|item| !item.value.is_empty()).unwrap_or(0);
        self.menu = Some(menu);
    }

    fn items(&self, menu: &Menu) -> Vec<Item> {
        let items = match menu.page {
            Page::Root => self.root_items(),
            page => self.choices(page, &page.read(&menu.before)),
        };
        let query = fold(&menu.query);
        items.into_iter().filter(|item| fold(&item.label).contains(query.trim())).collect()
    }

    fn root_items(&self) -> Vec<Item> {
        let config = &self.store.config;
        let setting = |page: Page| Item {
            label: tr(page.title()).into(),
            value: page.label(&page.read(config)),
            command: Command::Open(page),
        };
        let onoff = |on| tr(if on { "on" } else { "off" });
        let others = [
            ("Punctuation in tests", onoff(config.punctuation), Command::TogglePunctuation),
            ("Show the keyboard", onoff(config.keyboard), Command::ToggleKeyboard),
            ("Stats", "F2", Command::ShowStats),
            ("Shortcuts", "F1", Command::ShowHelp),
            ("Quit", "Ctrl Q", Command::Quit),
        ];
        let others = others.into_iter().map(|(label, value, command)| Item {
            label: tr(label).into(),
            value: value.into(),
            command,
        });
        page::SETTINGS.into_iter().map(setting).chain(others).collect()
    }

    fn choices(&self, page: Page, chosen: &str) -> Vec<Item> {
        let item = |value: String| Item {
            label: page.label(&value),
            value: if value == chosen { "✓".into() } else { String::new() },
            command: Command::Choose(page, value),
        };
        page.values(self).into_iter().map(item).collect()
    }

    pub fn menu_key(&mut self, ctx: &egui::Context, key: Key) {
        let Some(menu) = &self.menu else { return };
        let mut items = self.items(menu);
        let Some(menu) = &mut self.menu else { return };
        let before = menu.at;
        if menu.step(key, items.len()) {
            if menu.at != before {
                self.preview();
            }
            return;
        }
        match key {
            Key::Backspace if menu.query.pop().is_some() => menu.at = 0,
            Key::Escape | Key::Backspace => self.leave_menu_page(),
            Key::Enter if menu.at < items.len() => {
                let command = items.swap_remove(menu.at).command;
                self.run(ctx, command);
            }
            _ => {}
        }
    }

    /// Leaving without Enter undoes the preview.
    fn leave_menu_page(&mut self) {
        let Some(menu) = self.menu.take() else { return };
        self.store.config = menu.before;
        if menu.from_root {
            self.return_to_root(menu.page);
        }
    }

    /// The first page again, on the setting that was just visited.
    fn return_to_root(&mut self, page: Page) {
        let mut menu = Menu::root(&self.store.config);
        menu.at = page::SETTINGS.iter().position(|setting| *setting == page).unwrap_or(0);
        self.menu = Some(menu);
    }

    /// Themes, sounds and volume are easier to pick by trying them.
    fn preview(&mut self) {
        let Some(menu) = &self.menu else { return };
        if !matches!(menu.page, Page::Theme | Page::Switch | Page::Volume) {
            return;
        }
        let item = self.items(menu).into_iter().nth(menu.at);
        if let Some(Item { command: Command::Choose(page, value), .. }) = item {
            page.write(&value, &mut self.store.config);
            if page != Page::Theme {
                self.preview_switch();
            }
        }
    }

    fn run(&mut self, ctx: &egui::Context, command: Command) {
        match command {
            Command::Open(page) => {
                self.open_picker(page);
                if let Some(menu) = &mut self.menu {
                    menu.from_root = true;
                }
            }
            Command::Choose(page, value) => self.choose(page, &value),
            Command::TogglePunctuation => {
                self.store.config.punctuation ^= true;
                self.keep_settings();
                self.restart();
            }
            Command::ToggleKeyboard => {
                self.store.config.keyboard ^= true;
                self.keep_settings();
            }
            Command::ShowStats => (self.menu, self.screen) = (None, Screen::Stats),
            Command::ShowHelp => (self.menu, self.help) = (None, true),
            Command::Quit => ctx.send_viewport_cmd(ViewportCommand::Close),
        }
    }

    fn choose(&mut self, page: Page, value: &str) {
        page.write(value, &mut self.store.config);
        self.store.save_config();
        self.settle();
        match page {
            Page::Mode => self.set_mode(value),
            Page::Target if !self.session.running() => self.restart(),
            _ => {}
        }
        // What to type and how are picked to start typing; the rest to look around.
        let done = matches!(page, Page::Mode | Page::Subject | Page::Layout);
        let from_root = self.menu.take().is_some_and(|menu| menu.from_root);
        if from_root && !done {
            self.return_to_root(page);
        }
    }

    /// Saves a switch flipped on the first page, which stays open.
    fn keep_settings(&mut self) {
        self.store.save_config();
        if let Some(menu) = &mut self.menu {
            menu.before = self.store.config.clone();
        }
    }
}
