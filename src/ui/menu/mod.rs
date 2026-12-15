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
    Toggle(Flag),
    ShowStats,
    ShowHelp,
    Quit,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Flag {
    Punctuation,
    Numbers,
    Keyboard,
    Guide,
    Strict,
    Live,
    Highlight,
    Motion,
    Mute,
}

impl Flag {
    fn value(self, config: &mut Config) -> &mut bool {
        match self {
            Self::Punctuation => &mut config.punctuation,
            Self::Numbers => &mut config.numbers,
            Self::Keyboard => &mut config.keyboard,
            Self::Guide => &mut config.guide,
            Self::Strict => &mut config.strict,
            Self::Live => &mut config.live_stats,
            Self::Highlight => &mut config.highlight,
            Self::Motion => &mut config.motion,
            Self::Mute => &mut config.muted,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Group {
    All,
    Typing,
    Sound,
    Display,
}

const GROUPS: [(Group, &str); 4] = [
    (Group::All, "All"),
    (Group::Typing, "Typing"),
    (Group::Sound, "Sound"),
    (Group::Display, "Display"),
];

impl Command {
    fn group(&self) -> Group {
        match self {
            Self::Open(Page::Volume | Page::Switch | Page::Effects) | Self::Toggle(Flag::Mute) => {
                Group::Sound
            }
            Self::Open(Page::Theme | Page::Interface | Page::Caret | Page::Size)
            | Self::Toggle(Flag::Live | Flag::Motion | Flag::Highlight | Flag::Keyboard) => {
                Group::Display
            }
            Self::Open(_) | Self::Toggle(_) => Group::Typing,
            _ => Group::All,
        }
    }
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
    from_root: Option<Group>,
    group: Group,
    /// The settings to return to when a preview is cancelled.
    before: Config,
}

impl Menu {
    pub fn root(config: &Config) -> Self {
        Menu::on(Page::Root, config)
    }

    fn on(page: Page, config: &Config) -> Self {
        let before = config.clone();
        Menu {
            page,
            query: String::new(),
            at: 0,
            top: 0,
            from_root: None,
            group: Group::All,
            before,
        }
    }

    fn select_group(&mut self, group: Group) {
        self.group = group;
        self.query.clear();
        (self.at, self.top) = (0, 0);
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
        if self.page == Page::Root && matches!(key, Key::ArrowLeft | Key::ArrowRight) {
            let at = GROUPS.iter().position(|(g, _)| *g == self.group).unwrap();
            let step = if key == Key::ArrowLeft { GROUPS.len() - 1 } else { 1 };
            self.select_group(GROUPS[(at + step) % GROUPS.len()].0);
            return true;
        }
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
        items
            .into_iter()
            .filter(|item| {
                if menu.page == Page::Root && menu.group != Group::All && query.is_empty() {
                    item.command.group() == menu.group
                } else {
                    fold(&item.label).contains(query.trim())
                }
            })
            .collect()
    }

    fn root_items(&self) -> Vec<Item> {
        let config = &self.store.config;
        let setting = |page: Page| Item {
            label: tr(page.title()).into(),
            value: page.label(&page.read(config)),
            command: Command::Open(page),
        };
        let others = [
            ("Stats", "F2", Command::ShowStats),
            ("Shortcuts", "F1", Command::ShowHelp),
            ("Quit", "Ctrl Q", Command::Quit),
        ];
        let others = others.into_iter().map(|(label, value, command)| Item {
            label: tr(label).into(),
            value: value.into(),
            command,
        });
        page::SETTINGS.into_iter().map(setting).chain(self.toggles()).chain(others).collect()
    }

    fn toggles(&self) -> Vec<Item> {
        let mut config = self.store.config.clone();
        [
            ("Punctuation in tests", Flag::Punctuation),
            ("Numbers in tests", Flag::Numbers),
            ("Stop on errors", Flag::Strict),
            ("Show the keyboard", Flag::Keyboard),
            ("Guide in tests", Flag::Guide),
            ("Highlight current word", Flag::Highlight),
            ("Live stats", Flag::Live),
            ("Animations", Flag::Motion),
            ("Mute all sounds", Flag::Mute),
        ]
        .into_iter()
        .map(|(label, flag)| Item {
            label: tr(label).into(),
            value: tr(if *flag.value(&mut config) { "on" } else { "off" }).into(),
            command: Command::Toggle(flag),
        })
        .collect()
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
        self.cancel_preview();
        if let Some(group) = menu.from_root {
            self.return_to_root(menu.page, group);
        }
    }

    /// The first page again, on the setting that was just visited.
    fn return_to_root(&mut self, page: Page, group: Group) {
        let mut menu = Menu::root(&self.store.config);
        menu.group = group;
        menu.at = self
            .items(&menu)
            .iter()
            .position(|item| item.command == Command::Open(page))
            .unwrap_or(0);
        self.menu = Some(menu);
    }

    /// Themes, sounds and volume are easier to pick by trying them.
    fn preview(&mut self) {
        let Some(menu) = &self.menu else { return };
        if !matches!(menu.page, Page::Theme | Page::Switch | Page::Volume | Page::Effects) {
            return;
        }
        let item = self.items(menu).into_iter().nth(menu.at);
        if let Some(Item { command: Command::Choose(page, value), .. }) = item {
            page.write(&value, &mut self.store.config);
            if page == Page::Effects {
                self.cue(crate::system::cues::Cue::Finish);
            } else if page != Page::Theme {
                self.preview_switch();
            }
        }
    }

    fn run(&mut self, ctx: &egui::Context, command: Command) {
        match command {
            Command::Open(page) => {
                let group = self.menu.as_ref().map(|m| m.group);
                self.open_picker(page);
                if let Some(menu) = &mut self.menu {
                    menu.from_root = group;
                }
            }
            Command::Choose(page, value) => self.choose(page, &value),
            Command::Toggle(flag) => self.toggle(flag),
            Command::ShowStats => (self.menu, self.screen) = (None, Screen::Stats),
            Command::ShowHelp => (self.menu, self.help) = (None, true),
            Command::Quit => ctx.send_viewport_cmd(ViewportCommand::Close),
        }
    }

    fn toggle(&mut self, flag: Flag) {
        *flag.value(&mut self.store.config) ^= true;
        self.keep_settings();
        self.session.strict = self.store.config.strict;
        if matches!(flag, Flag::Punctuation | Flag::Numbers)
            && !self.material.is_code()
            && matches!(
                self.session.mode,
                crate::typing::Mode::Time(_)
                    | crate::typing::Mode::Words(_)
                    | crate::typing::Mode::Survival
            )
        {
            self.restart();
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
        let from_root = self.menu.take().and_then(|menu| menu.from_root);
        if let Some(group) = from_root
            && !done
        {
            self.return_to_root(page, group);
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
