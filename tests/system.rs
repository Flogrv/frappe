//! The desktop, the disk, the themes and the recordings.

mod common;

use common::scratch;
use frappe::system::audio::{SWITCHES, decode};
use frappe::system::desktop::{Desktop, Paths, layout};
use frappe::system::store::{Run, Store};
use frappe::system::summary::Summary;
use frappe::ui::theme::{self, Palette, contrast};

fn layout_of(name: &str) -> &'static str {
    let devices = serde_json::json!({"keyboards": [
        {"active_keymap": "English (US)", "main": false},
        {"active_keymap": name, "main": true},
    ]});
    &layout(&devices).id
}

#[test]
fn layout_comes_from_the_main_keyboard() {
    let names = [
        ("French", "azerty"),
        ("French (AZERTY)", "azerty"),
        ("French (BEPO)", "bepo"),
        ("French (Canada)", "qwerty"),
        ("German (no dead keys)", "qwertz"),
        ("English (UK)", "qwerty-uk"),
        ("English (Dvorak)", "dvorak"),
        ("English (Colemak)", "colemak"),
        ("English (Colemak-DH)", "qwerty"),
        ("Spanish", "qwerty-es"),
        ("Italian", "qwerty-it"),
        ("Portuguese", "qwerty-pt"),
        ("English (US)", "qwerty"),
        ("Georgian", "qwerty"),
    ];
    for (name, expected) in names {
        assert_eq!(layout_of(name), expected, "{name}");
    }
    assert_eq!(layout(&serde_json::json!({})).id, "qwerty");
}

#[test]
fn every_theme_is_easy_to_read() {
    let themes = theme::list("themes".as_ref(), &["/usr/share/omarchy/themes".into()]);
    for (name, p) in themes {
        assert!(contrast(p.sub, p.bg) >= 3.5, "{name}: text to type");
        assert!(contrast(p.fg, p.bg) >= 4.5, "{name}: typed text");
        assert!(contrast(p.accent, p.bg) >= 2.9, "{name}: accent");
        assert!(contrast(p.error, p.bg) >= 2.9, "{name}: mistakes");
    }
}

#[test]
fn every_theme_file_is_built_in() {
    for entry in std::fs::read_dir("themes").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "toml") {
            continue;
        }
        let name = path.file_stem().unwrap().to_str().unwrap();
        assert!(theme::read(&path).is_some(), "{name} lacks a color");
        assert!(Palette::built_in(name).is_some(), "add {name} to the list in src/ui/theme.rs");
    }
}

#[test]
fn your_own_themes_are_found_by_file_name() {
    let dir = scratch("own-themes");
    std::fs::copy("themes/olivia.toml", dir.join("deep-forest.toml")).unwrap();
    let themes = theme::list(&dir, &[]);
    assert!(themes.iter().any(|(name, _)| name == "deep forest"));
}

#[test]
fn desktop_falls_back_without_omarchy() {
    let dir = scratch("desktop");
    let paths = Paths {
        colors: dir.join("colors.toml"),
        language: dir.join("language"),
        themes: vec![],
        hyprctl: false,
    };
    assert_eq!(paths.read(), Desktop::default());
    let colors = "accent = \"#89b4fa\"\nbackground = \"#1e1e2e\"\nforeground = \"#cdd6f4\"\n";
    std::fs::write(&paths.colors, colors).unwrap();
    std::fs::write(&paths.language, "fr\n").unwrap();
    let desktop = paths.read();
    assert_eq!(desktop.language, "fr");
    assert_eq!(desktop.palette.accent.to_hex(), "#89b4faff");
    assert!(Palette::from_colors("accent = \"#89b4fa\"").is_none());
}

#[test]
fn recordings_are_sound_and_level() {
    for (id, _, pack) in SWITCHES {
        for wav in pack {
            assert_eq!(&wav[..4], b"RIFF", "{id}");
            assert_eq!(u32::from_le_bytes(wav[24..28].try_into().unwrap()), 48_000, "{id}");
            let samples = decode(wav);
            let peak = samples.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            assert!((0.01..0.95).contains(&peak), "{id}: {peak}");
            // The click comes within 3 ms, or keys would feel late.
            let start = samples.iter().position(|s| s.abs() > peak * 0.05).unwrap();
            assert!(start < 144, "{id}: {start}");
        }
    }
}

fn run(day: i64) -> Run {
    Run {
        day,
        at: 0,
        mode: "lesson".into(),
        words: "fr".into(),
        wpm: 30.0,
        raw: 32.0,
        accuracy: 97.0,
        consistency: 80.0,
        seconds: 40.0,
    }
}

#[test]
fn store_remembers() {
    let dir = scratch("store");
    let mut store = Store::open(&dir, &dir);
    store.config.theme = "olivia".into();
    store.save_config();
    store.progress.entry("fr".into()).or_default().keys.entry('é').or_default().hit(250.0);
    store.save_progress();
    for day in [10, 11, 12, 14] {
        store.add_run(run(day));
    }
    assert!(store.trouble.is_none());
    assert_eq!((store.streak(12), store.streak(13), store.streak(14)), (3, 3, 1));

    let again = Store::open(&dir, &dir);
    assert_eq!(again.config, store.config);
    assert_eq!(again.progress, store.progress);
    assert_eq!(again.runs, store.runs);
}

#[test]
fn the_summary_needs_no_history() {
    let dir = scratch("summary");
    let mut store = Store::open(&dir, &dir);
    store.save_summary();
    assert_eq!(Summary::load(&dir), None, "nothing to say before the first run");
    for day in [10, 11, 12] {
        store.add_run(run(day));
    }
    std::fs::remove_file(dir.join("runs.jsonl")).unwrap();
    let summary = Summary::load(&dir).unwrap();
    assert_eq!(summary.describe(12), "30 wpm · 3 days in a row");
    assert_eq!(summary.describe(13), "30 wpm · 3 days in a row", "today can still count");
    assert_eq!(summary.describe(14), "30 wpm");

    std::fs::write(dir.join("summary.json"), "x".repeat(1 << 20)).unwrap();
    assert_eq!(Summary::load(&dir), None);
}

#[test]
fn store_keeps_damaged_files_aside() {
    let dir = scratch("damaged");
    std::fs::write(dir.join("progress.json"), "{oops").unwrap();
    let store = Store::open(&dir, &dir);
    assert!(store.trouble.is_some());
    assert!(store.progress.is_empty());
    assert_eq!(std::fs::read_to_string(dir.join("progress.json.damaged")).unwrap(), "{oops");
}

#[test]
fn feedback_sounds_are_short_and_fade_out_without_clipping() {
    use frappe::system::cues::Cue;
    for cue in [Cue::Miss, Cue::Combo, Cue::Finish, Cue::Unlock, Cue::Lost] {
        let samples = cue.render();
        assert!(samples.len() < 48_000);
        assert!(samples.iter().all(|v| v.abs() < 0.8));
        assert!(samples.iter().take(500).any(|v| v.abs() > 0.05));
        assert!(samples.last().unwrap().abs() < 0.001);
    }
}
