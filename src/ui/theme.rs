//! Colors. The default follows the Omarchy theme; the rest are built in or
//! read from the themes installed on this machine.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use eframe::egui::Color32;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Palette {
    pub bg: Color32,
    /// Panels and keycaps, one step off the background.
    pub panel: Color32,
    pub fg: Color32,
    /// Text still to type, labels.
    pub sub: Color32,
    pub accent: Color32,
    pub error: Color32,
}

macro_rules! themes {
    ($($name:literal),+ $(,)?) => {
        /// Each theme's file name and content.
        const BUILT_IN: &[(&str, &str)] =
            &[$(($name, include_str!(concat!("../../themes/", $name, ".toml")))),+];
    };
}

// To add a theme, put its file in themes/ and its name here.
themes! {
    "serika-dark",
    "serika",
    "olivia",
    "botanical",
    "matcha",
    "sakura",
    "ocean",
    "lavender",
    "terracotta",
    "carbon",
    "paper",
    "sand",
    "midnight",
    "mono",
}

fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// WCAG relative luminance.
fn luminance(color: Color32) -> f32 {
    let linear = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
}

pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    // Rounded per channel: truncating would tint near-black grays.
    let t = t.clamp(0.0, 1.0);
    let blend = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    Color32::from_rgb(blend(a.r(), b.r()), blend(a.g(), b.g()), blend(a.b(), b.b()))
}

/// Moves a color toward the text color until it can be read on the background.
fn readable(color: Color32, bg: Color32, fg: Color32, least: f32) -> Color32 {
    (0..=20)
        .map(|step| mix(color, fg, step as f32 / 20.0))
        .find(|&c| contrast(c, bg) >= least)
        .unwrap_or(fg)
}

impl Palette {
    pub fn new(bg: Color32, fg: Color32, muted: Color32, accent: Color32, error: Color32) -> Self {
        Palette {
            bg,
            panel: mix(bg, fg, 0.07),
            fg,
            // Many themes mute text past reading; this is the text to read here.
            sub: readable(muted, bg, fg, 3.6),
            accent: readable(accent, bg, fg, 3.0),
            error: readable(error, bg, fg, 3.0),
        }
    }

    pub fn built_in(name: &str) -> Option<Self> {
        let (_, colors) = BUILT_IN.iter().find(|theme| theme.0 == name)?;
        Palette::from_colors(colors)
    }

    /// Reads a theme in Omarchy's colors.toml format: `key = "#rrggbb"` lines.
    pub fn from_colors(text: &str) -> Option<Self> {
        let colors: HashMap<&str, Color32> = text
            .lines()
            .filter_map(|line| {
                let (key, value) = line.split_once('=')?;
                let value = value.trim().trim_matches(['"', '\'']);
                Some((key.trim(), Color32::from_hex(value).ok()?))
            })
            .collect();
        let get = |key| colors.get(key).copied();
        let (bg, fg) = (get("background")?, get("foreground")?);
        let muted = get("muted").unwrap_or(mix(bg, fg, 0.4));
        let error = get("red").unwrap_or(rgb(0xca4754));
        Some(Palette::new(bg, fg, muted, get("accent")?, error))
    }

    pub fn toward(self, other: Self, t: f32) -> Self {
        Palette {
            bg: mix(self.bg, other.bg, t),
            panel: mix(self.panel, other.panel, t),
            fg: mix(self.fg, other.fg, t),
            sub: mix(self.sub, other.sub, t),
            accent: mix(self.accent, other.accent, t),
            error: mix(self.error, other.error, t),
        }
    }

    /// Black or white, whichever reads on the accent.
    pub fn on_accent(self) -> Color32 {
        if luminance(self.accent) > 0.179 { Color32::BLACK } else { Color32::WHITE }
    }
}

impl Default for Palette {
    /// Without Omarchy: its fallback accent on a dark window.
    fn default() -> Self {
        Palette::new(rgb(0x0e0e10), rgb(0xe6e6e8), rgb(0x6a6a70), rgb(0xffd60a), rgb(0xff5c5c))
    }
}

/// Every theme to choose from: built in, then your own files, then the ones
/// installed for Omarchy. The first of a name wins.
pub fn list(own: &Path, omarchy: &[PathBuf]) -> Vec<(String, Palette)> {
    let built_in = BUILT_IN
        .iter()
        .filter_map(|(name, colors)| Some((display_name(name), Palette::from_colors(colors)?)));
    let mut themes: Vec<(String, Palette)> = built_in.collect();
    let installed = omarchy.iter().flat_map(|dir| find(dir, |folder| folder.join("colors.toml")));
    let own = find(own, |file| file.with_extension("toml"));
    for (name, palette) in own.into_iter().chain(installed) {
        if !themes.iter().any(|theme| theme.0 == name) {
            themes.push((name, palette));
        }
    }
    themes
}

/// The themes in a directory, by name. `colors` says where an entry of the
/// directory keeps its colors.
fn find(dir: &Path, colors: fn(&Path) -> PathBuf) -> Vec<(String, Palette)> {
    let entries = fs::read_dir(dir).into_iter().flatten().flatten();
    let mut found: Vec<_> = entries
        .filter_map(|entry| {
            let path = entry.path();
            let name = display_name(&path.file_stem()?.to_string_lossy());
            Some((name, read(&colors(&path))?))
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

fn display_name(file: &str) -> String {
    file.replace('-', " ")
}

pub fn read(path: &Path) -> Option<Palette> {
    Palette::from_colors(&fs::read_to_string(path).ok()?)
}
