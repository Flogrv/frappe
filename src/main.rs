//! Opens the window.

use std::path::PathBuf;

use eframe::egui;
use frappe::app::{App, Folders};
use frappe::system::clock::{today, zone};
use frappe::system::desktop::{self, Paths};
use frappe::system::summary::Summary;

struct Window(App);

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.0.frame(ui);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.0.colors.bg.to_normalized_gamma_f32()
    }
}

fn main() -> eframe::Result {
    if let Some(argument) = std::env::args().nth(1) {
        println!("{}", answer(&argument));
        return Ok(());
    }
    let options = eframe::NativeOptions {
        // The app id ties the window to frappe.desktop and its icon.
        viewport: egui::ViewportBuilder::default()
            .with_app_id("frappe")
            .with_title("frappe")
            .with_inner_size([1040.0, 720.0])
            .with_min_inner_size([480.0, 360.0]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native("frappe", options, Box::new(|creation| Ok(Box::new(open(creation)))))
}

/// Commands that need no window.
fn answer(argument: &str) -> String {
    match argument {
        "--version" | "-V" => format!("frappe {}", env!("CARGO_PKG_VERSION")),
        "--summary" => Summary::load(&data_dir())
            .map_or(String::new(), |summary| summary.describe(today(zone()))),
        _ => "frappe: learn to touch-type, calmly. Run it without arguments.\n\n\
              --summary  your speed and streak, on one line\n\
              --version  the version"
            .into(),
    }
}

fn open(creation: &eframe::CreationContext) -> Window {
    let paths = Paths::system();
    let folders = Folders { themes: paths.themes.clone(), config: config_dir(), data: data_dir() };
    let first = paths.read();
    let shared = desktop::watch(paths, first, creation.egui_ctx.clone());
    Window(App::new(&creation.egui_ctx, shared, &folders, false))
}

fn config_dir() -> PathBuf {
    xdg("XDG_CONFIG_HOME", ".config")
}

fn data_dir() -> PathBuf {
    xdg("XDG_DATA_HOME", ".local/share")
}

fn xdg(variable: &str, fallback: &str) -> PathBuf {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home.join(fallback))
        .join("frappe")
}
