//! The pages of the menu, one per setting: its name, its choices, and where
//! the choice is kept.

use crate::app::App;
use crate::keyboard::Layout;
use crate::system::audio::SWITCHES;
use crate::system::i18n::tr;
use crate::system::store::Config;
use crate::typing::material::{SUBJECTS, Subject};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Root,
    Mode,
    Theme,
    Switch,
    Volume,
    Subject,
    Layout,
    Target,
    Interface,
    Effects,
    Caret,
    Size,
}

/// In the order the root page lists them.
pub const SETTINGS: [Page; 11] = [
    Page::Subject,
    Page::Layout,
    Page::Mode,
    Page::Theme,
    Page::Switch,
    Page::Volume,
    Page::Target,
    Page::Interface,
    Page::Effects,
    Page::Caret,
    Page::Size,
];

const MODES: [&str; 11] = [
    "lesson",
    "time 15",
    "time 30",
    "time 60",
    "time 120",
    "words 10",
    "words 25",
    "words 50",
    "words 100",
    "daily",
    "survival",
];

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Page::Root => "Type to search",
            Page::Mode => "Mode",
            Page::Theme => "Theme",
            Page::Switch => "Switch sound",
            Page::Volume => "Volume",
            Page::Effects => "Game sounds",
            Page::Caret => "Cursor",
            Page::Size => "Text size",
            Page::Subject => "Language to type",
            Page::Layout => "Keyboard layout",
            Page::Target => "Target speed",
            Page::Interface => "Interface language",
        }
    }

    pub fn values(self, app: &App) -> Vec<String> {
        let auto = std::iter::once("auto".to_string());
        match self {
            Page::Root => Vec::new(),
            Page::Mode => MODES.map(String::from).to_vec(),
            Page::Theme => std::iter::once("omarchy".to_string())
                .chain(app.themes.iter().map(|theme| theme.0.clone()))
                .collect(),
            Page::Switch => {
                SWITCHES.iter().map(|pack| pack.0.to_string()).chain(["off".into()]).collect()
            }
            Page::Caret => ["line", "block", "underline"].map(String::from).into(),
            Page::Size => [18, 22, 26, 30, 34].map(|n| n.to_string()).into(),
            Page::Volume | Page::Effects => (0..=10).map(|n| (n * 10).to_string()).collect(),
            Page::Target => [20, 25, 30, 35, 40, 50, 60, 70, 80, 100].map(|n| n.to_string()).into(),
            Page::Subject => auto.chain(SUBJECTS.iter().map(|s| s.id.to_string())).collect(),
            Page::Layout => auto.chain(Layout::all().iter().map(|l| l.id.clone())).collect(),
            Page::Interface => ["auto", "fr", "en"].map(String::from).to_vec(),
        }
    }

    pub fn read(self, config: &Config) -> String {
        match self {
            Page::Root => String::new(),
            Page::Mode => config.mode.clone(),
            Page::Theme => config.theme.clone(),
            Page::Switch => config.switch.clone(),
            Page::Volume => config.volume.to_string(),
            Page::Effects => config.effects.to_string(),
            Page::Caret => config.caret.clone(),
            Page::Size => config.text_size.to_string(),
            Page::Subject => config.words.clone(),
            Page::Layout => config.board.clone(),
            Page::Target => config.target_wpm.to_string(),
            Page::Interface => config.interface.clone(),
        }
    }

    pub fn write(self, value: &str, config: &mut Config) {
        match self {
            Page::Root => {}
            Page::Mode => config.mode = value.into(),
            Page::Theme => config.theme = value.into(),
            Page::Switch => config.switch = value.into(),
            Page::Effects => config.effects = value.parse().unwrap_or(config.effects),
            Page::Caret => config.caret = value.to_string(),
            Page::Size => config.text_size = value.parse().unwrap_or(config.text_size),
            Page::Volume => config.volume = value.parse().unwrap_or(config.volume),
            Page::Subject => config.words = value.into(),
            Page::Layout => config.board = value.into(),
            Page::Target => config.target_wpm = value.parse().unwrap_or(config.target_wpm),
            Page::Interface => config.interface = value.into(),
        }
    }

    /// What a value is called in the menu.
    pub fn label(self, value: &str) -> String {
        match (self, value) {
            (Page::Theme, "omarchy") => tr("follow Omarchy").into(),
            (Page::Switch, id) => {
                let pack = SWITCHES.iter().find(|pack| pack.0 == id);
                pack.map_or(tr("off"), |pack| pack.1).into()
            }
            (Page::Caret, "block") => tr("block").into(),
            (Page::Caret, "underline") => tr("underline").into(),
            (Page::Caret, _) => tr("line").into(),
            (Page::Volume | Page::Effects, n) => format!("{n} %"),
            (Page::Target, n) => format!("{n} {}", tr("wpm")),
            (_, "auto") => tr("automatic").into(),
            (Page::Subject | Page::Interface, id) => {
                Subject::find(id).map_or(id, |subject| subject.name).into()
            }
            (Page::Layout, id) => {
                Layout::find(id).map_or_else(|| id.into(), |layout| layout.name.clone())
            }
            (Page::Mode, mode) => mode_label(mode),
            (_, value) => value.into(),
        }
    }
}

fn mode_label(mode: &str) -> String {
    match mode.split_once(' ') {
        Some(("time", n)) => format!("{} {n} s", tr("time")),
        Some((_, n)) => format!("{n} {}", tr("words")),
        None if mode == "daily" => tr("Daily challenge").into(),
        None if mode == "survival" => tr("Survival · 3 lives").into(),
        None => tr("lesson").into(),
    }
}
