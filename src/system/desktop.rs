//! What the desktop says: Omarchy's theme and language, Hyprland's rounding
//! and keyboard layout. Only ever reads; never changes Omarchy's config.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime};

use eframe::egui;

use crate::keyboard::Layout;
use crate::ui::theme::{self, Palette};

#[derive(Clone, PartialEq, Debug)]
pub struct Desktop {
    pub palette: Palette,
    pub language: String,
    pub rounding: f32,
    pub layout: &'static Layout,
}

impl Default for Desktop {
    fn default() -> Self {
        Desktop {
            palette: Palette::default(),
            language: "en".into(),
            rounding: 0.0,
            layout: Layout::standard(),
        }
    }
}

/// Where Omarchy keeps things. Tests point it at a temp directory.
#[derive(Clone)]
pub struct Paths {
    pub colors: PathBuf,
    pub language: PathBuf,
    pub themes: Vec<PathBuf>,
    pub hyprctl: bool,
}

impl Paths {
    pub fn system() -> Self {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
        let omarchy = std::env::var_os("OMARCHY_PATH").unwrap_or("/usr/share/omarchy".into());
        Paths {
            colors: home.join(".local/state/omarchy/current/theme/colors.toml"),
            language: home.join(".config/omarchy/language"),
            themes: vec![
                PathBuf::from(omarchy).join("themes"),
                home.join(".config/omarchy/themes"),
            ],
            hyprctl: std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some(),
        }
    }

    fn changed(&self) -> [Option<SystemTime>; 2] {
        [&self.colors, &self.language]
            .map(|path| fs::metadata(path).and_then(|meta| meta.modified()).ok())
    }

    pub fn read(&self) -> Desktop {
        let mut desktop = Desktop {
            palette: theme::read(&self.colors).unwrap_or_default(),
            language: self.read_language().unwrap_or_else(|| "en".into()),
            ..Desktop::default()
        };
        if self.hyprctl {
            if let Some(value) = hyprctl(&["getoption", "decoration:rounding"]) {
                desktop.rounding = value["int"].as_f64().unwrap_or(0.0).max(0.0) as f32;
            }
            if let Some(value) = hyprctl(&["devices"]) {
                desktop.layout = layout(&value);
            }
        }
        desktop
    }

    fn read_language(&self) -> Option<String> {
        let text = fs::read_to_string(&self.language).ok()?;
        let code = text.lines().next()?.trim();
        (!code.is_empty()).then(|| code.to_string())
    }
}

fn hyprctl(arguments: &[&str]) -> Option<serde_json::Value> {
    let output = Command::new("hyprctl").arg("-j").args(arguments).output().ok()?;
    serde_json::from_slice(&output.stdout).ok()
}

/// How xkb's names for layouts begin, and the layout here. The first match
/// wins, so exceptions come before the rule.
const LAYOUT_NAMES: &[(&str, &str)] = &[
    ("French (BEPO", "bepo"),
    ("French (Canada", "qwerty"),
    ("French (Dvorak", "qwerty"),
    ("French (US", "qwerty"),
    ("French", "azerty"),
    ("German (Dvorak", "qwerty"),
    ("German", "qwertz"),
    ("English (UK", "qwerty-uk"),
    ("English (Dvorak", "dvorak"),
    ("English (Colemak-DH", "qwerty"),
    ("English (Colemak", "colemak"),
    ("Spanish (Latin", "qwerty"),
    ("Spanish", "qwerty-es"),
    ("Italian", "qwerty-it"),
    ("Portuguese (Brazil", "qwerty"),
    ("Portuguese", "qwerty-pt"),
];

/// The main keyboard's layout in use, from `hyprctl -j devices`.
pub fn layout(devices: &serde_json::Value) -> &'static Layout {
    let keyboards = devices["keyboards"].as_array().map(Vec::as_slice).unwrap_or_default();
    let main = keyboards.iter().find(|k| k["main"] == true).or(keyboards.first());
    let name = main.and_then(|k| k["active_keymap"].as_str()).unwrap_or_default();
    LAYOUT_NAMES
        .iter()
        .find(|(start, _)| name.starts_with(start))
        .and_then(|(_, id)| Layout::find(id))
        .unwrap_or(Layout::standard())
}

/// Keeps an eye on the theme and language files and repaints when they change.
pub fn watch(paths: Paths, first: Desktop, ctx: egui::Context) -> Arc<Mutex<Desktop>> {
    let shared = Arc::new(Mutex::new(first));
    let writer = shared.clone();
    thread::spawn(move || follow(&paths, &writer, &ctx));
    shared
}

/// Looking at two timestamps a second costs nothing measurable, and unlike a
/// file watch it can't lose track when Omarchy swaps the whole directory.
fn follow(paths: &Paths, shared: &Mutex<Desktop>, ctx: &egui::Context) {
    let mut seen = paths.changed();
    let mut tick = 0;
    loop {
        thread::sleep(Duration::from_secs(1));
        tick += 1;
        let now = paths.changed();
        // Rounding and layout have no file to look at, so check now and then.
        if now == seen && tick % 15 != 0 {
            continue;
        }
        seen = now;
        let desktop = paths.read();
        let mut current = shared.lock().unwrap();
        if *current != desktop {
            *current = desktop;
            ctx.request_repaint();
        }
    }
}
