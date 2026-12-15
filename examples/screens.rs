//! Draws every screen to PNG files without opening a window:
//! cargo run --example screens -- <directory> [theme file]

#[path = "../tests/common/mod.rs"]
mod common;

use std::path::{Path, PathBuf};

use common::Rig;
use eframe::egui::{Key, vec2};
use frappe::app::Screen;
use frappe::keyboard::Layout;
use frappe::system::desktop::Desktop;
use frappe::system::store::{KeyStat, Run};
use frappe::ui::theme::{self, Palette};

fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("a directory"));
    std::fs::create_dir_all(&out).unwrap();
    let palette = match std::env::args().nth(2) {
        Some(file) => theme::read(Path::new(&file)).expect("a theme file"),
        None => Palette::default(),
    };
    let mut rig = Rig::new("screens", Desktop { palette, ..Desktop::default() });
    let mut save = |rig: &mut Rig, name: &str| rig.save(&out.join(format!("{name}.png")));

    lesson(&mut rig, &mut save);
    code(&mut rig, &mut save);
    stats_and_result(&mut rig, &mut save);
    menus(&mut rig, &mut save);
    french(&mut rig, &mut save);
    sizes(&mut rig, &mut save);
    challenges(&mut rig, &mut save);
    let _ = std::fs::remove_dir_all(&rig.dir);
}

type Save<'a> = &'a mut dyn FnMut(&mut Rig, &str);

/// Made-up practice, so the stats have something to show.
fn history(rig: &mut Rig) {
    let today = rig.app.today();
    for i in 0..64 {
        let wave = ((i * 37 % 17) as f32 - 8.0) * 0.7;
        rig.app.store.runs.push(Run {
            day: today - (63 - i) / 5,
            at: 0,
            mode: "lesson".into(),
            words: "en".into(),
            wpm: 24.0 + i as f32 * 0.42 + wave,
            raw: 30.0 + i as f32 * 0.42,
            accuracy: 92.0 + (i % 7) as f32,
            consistency: 70.0,
            seconds: 48.0,
        });
    }
    let progress = rig.app.store.progress.entry("en".into()).or_default();
    for (i, ch) in "etaoinshrdlucmfwyg".chars().enumerate() {
        let ms = 230.0 + (i * 53 % 11) as f32 * 16.0 + i as f32 * 9.0;
        progress.keys.insert(ch, KeyStat { hits: 400 - i as u32 * 20, misses: 9, ms, slip: 0.02 });
    }
    progress.open = 18;
    rig.app.restart();
}

fn mid_word(rig: &mut Rig, count: usize) {
    rig.type_along(count, 0.2, 23);
    for _ in 0..8 {
        rig.frame(vec![]);
    }
}

fn lesson(rig: &mut Rig, save: Save) {
    rig.rest();
    save(rig, "first");
    history(rig);
    rig.rest();
    save(rig, "lesson");
    mid_word(rig, 74);
    save(rig, "typing");
}

fn code(rig: &mut Rig, save: Save) {
    rig.app.store.config.words = "rust".into();
    rig.rest();
    save(rig, "code-lesson");
    rig.app.set_mode("time 60");
    rig.rest();
    save(rig, "code-start");
    mid_word(rig, 90);
    save(rig, "code");
}

fn stats_and_result(rig: &mut Rig, save: Save) {
    rig.app.store.config.words = "en".into();
    rig.app.screen = Screen::Stats;
    rig.rest();
    rig.app.screen = Screen::Stats;
    rig.rest();
    save(rig, "stats");
    rig.app.set_mode("time 30");
    rig.rest();
    rig.type_along(400, 0.17, 27);
    rig.rest();
    save(rig, "result");
    rig.press(Key::Tab);
}

fn menus(rig: &mut Rig, save: Save) {
    for (key, name) in
        [(Key::Escape, "menu"), (Key::F4, "subjects"), (Key::F3, "layouts"), (Key::F1, "help")]
    {
        rig.press(key);
        rig.rest();
        save(rig, name);
        rig.press(Key::Escape);
    }
    rig.press(Key::Escape);
    rig.text("theme");
    rig.press(Key::Enter);
    for _ in 0..5 {
        rig.press(Key::ArrowDown);
    }
    rig.rest();
    save(rig, "themes");
    rig.press(Key::Escape);
    rig.press(Key::Escape);
}

fn french(rig: &mut Rig, save: Save) {
    let mut desktop = rig.desktop.lock().unwrap();
    desktop.language = "fr".into();
    desktop.layout = Layout::find("azerty").unwrap();
    drop(desktop);
    rig.app.store.config.words = "auto".into();
    rig.app.set_mode("lesson");
    rig.rest();
    save(rig, "french");
}

fn sizes(rig: &mut Rig, save: Save) {
    for (name, w, h) in [("narrow", 790.0, 860.0), ("small", 520.0, 420.0), ("wide", 1580.0, 860.0)]
    {
        rig.size = vec2(w, h);
        rig.rest();
        save(rig, name);
    }
}

fn challenges(rig: &mut Rig, save: Save) {
    rig.size = vec2(1040.0, 720.0);
    rig.app.set_mode("daily");
    rig.rest();
    save(rig, "daily");
    rig.app.set_mode("survival");
    rig.type_along(24, 0.2, 0);
    rig.text("¤");
    rig.type_along(14, 0.2, 0);
    save(rig, "survival");
    rig.text("¤¤");
    assert!(rig.app.session.lost());
    rig.rest();
    save(rig, "lost");
    rig.size = vec2(480.0, 360.0);
    rig.rest();
    save(rig, "compact-result");
    rig.press(Key::Escape);
    rig.press(Key::ArrowRight);
    rig.rest();
    save(rig, "compact-menu");
}
