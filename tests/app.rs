//! The whole app, driven like a person would.

mod common;

use std::sync::{Mutex, MutexGuard};

use common::{Rig, scratch};
use eframe::egui::{Event, Key, Modifiers, vec2};
use frappe::app::{Screen, summary};
use frappe::keyboard::Layout;
use frappe::system::desktop::Desktop;
use frappe::system::i18n;
use frappe::typing::{Mark, Mode, Session, lesson};
use frappe::ui::theme::Palette;

/// The interface language is shared by the process, so these tests take turns.
static TURN: Mutex<()> = Mutex::new(());

fn take_turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn on(board: &str) -> Desktop {
    Desktop { layout: Layout::find(board).unwrap(), ..Desktop::default() }
}

fn french() -> Desktop {
    Desktop { language: "fr".into(), ..on("azerty") }
}

fn session(text: &str) -> Session {
    Session::new(Mode::Words(2), &text.split(' ').map(String::from).collect::<Vec<_>>())
}

/// A key as the system reports it: its label, its place, and the text it types.
fn press(rig: &mut Rig, key: Key, physical_key: Key, modifiers: Modifiers, text: &str) {
    let physical_key = Some(physical_key);
    rig.frame(vec![
        Event::Key { key, physical_key, pressed: true, repeat: false, modifiers },
        Event::Text(text.into()),
    ]);
}

fn typed_right(rig: &Rig, count: usize) -> bool {
    let session = &rig.app.session;
    session.pos == count && session.cells[..count].iter().all(|cell| cell.mark == Mark::Right)
}

fn state(rig: &Rig) -> (&str, &str, bool) {
    (&rig.app.layout.id, rig.app.subject.id, rig.app.input.emulated)
}

#[test]
fn keys_follow_the_keyboard_on_screen() {
    let _turn = take_turn();
    // An AZERTY system, and frappe's own default of QWERTY.
    let mut rig = Rig::at(&scratch("emulated"), on("azerty"));
    assert_eq!(state(&rig), ("qwerty", "en", true));
    rig.app.session = session("a; m");
    // The system says q, m and space; the QWERTY positions say a, ; and space.
    press(&mut rig, Key::Q, Key::A, Modifiers::NONE, "q");
    press(&mut rig, Key::M, Key::Semicolon, Modifiers::NONE, "m");
    press(&mut rig, Key::Space, Key::Space, Modifiers::NONE, " ");
    assert!(typed_right(&rig, 3));

    // On the system's own layout the system's text is used as is.
    rig.app.store.config.board = "azerty".into();
    rig.rest();
    assert_eq!(state(&rig), ("azerty", "fr", false));
}

#[test]
fn dead_keys_and_altgr_work_by_position() {
    let _turn = take_turn();
    let mut rig = Rig::at(&scratch("dead"), Desktop::default());
    rig.app.store.config.board = "azerty".into();
    rig.rest();
    assert_eq!(state(&rig), ("azerty", "fr", true));
    rig.app.session = session("fê{ .");
    press(&mut rig, Key::F, Key::F, Modifiers::NONE, "f");
    press(&mut rig, Key::OpenBracket, Key::OpenBracket, Modifiers::NONE, "[");
    press(&mut rig, Key::E, Key::E, Modifiers::NONE, "e");
    assert!(typed_right(&rig, 2));
    press(&mut rig, Key::Num4, Key::Num4, Modifiers::ALT, "4");
    assert!(typed_right(&rig, 3));
}

#[test]
fn layout_and_language_are_one_key_away() {
    let _turn = take_turn();
    let mut rig = Rig::new("pickers", Desktop::default());
    rig.press(Key::F3);
    rig.text("dvo");
    rig.press(Key::Enter);
    assert_eq!(state(&rig), ("dvorak", "en", true));
    rig.press(Key::F4);
    rig.text("rust");
    rig.press(Key::Enter);
    assert!(rig.app.menu.is_none());
    assert_eq!(state(&rig), ("dvorak", "rust", true));
    rig.press(Key::F4);
    rig.press(Key::Escape);
    assert!(rig.app.menu.is_none(), "opened directly, closed directly");
}

#[test]
fn code_is_typed_line_by_line() {
    let _turn = take_turn();
    let mut rig = Rig::new("code", Desktop::default());
    rig.app.store.config.words = "python".into();
    rig.app.set_mode("words 25");
    rig.rest();
    rig.type_along(2000, 0.15, 0);
    assert_eq!(rig.app.screen, Screen::Result);
    let finished = rig.app.finished.as_ref().unwrap();
    assert_eq!((finished.outcome.accuracy, finished.recorded), (100.0, true));
    assert_eq!(rig.app.store.runs.last().unwrap().words, "python");

    rig.app.set_mode("time 15");
    rig.rest();
    rig.type_along(2000, 0.15, 9);
    assert_eq!(rig.app.screen, Screen::Result);
    rig.rest();
}

#[test]
fn code_lessons_open_symbols() {
    let _turn = take_turn();
    let mut rig = Rig::new("symbols", Desktop::default());
    rig.app.store.config.words = "rust".into();
    rig.rest();
    assert!(rig.app.open_characters().iter().all(|ch| !ch.is_alphabetic()));
    for _ in 0..14 {
        rig.type_along(400, 0.18, 0);
    }
    assert!(rig.app.open > lesson::START);
    rig.press(Key::F2);
    rig.rest();
}

#[test]
fn lessons_flow_and_open_letters() {
    let _turn = take_turn();
    let mut rig = Rig::new("lessons", french());
    assert_eq!(rig.app.subject.id, "fr");
    assert_eq!(rig.app.session.mode, Mode::Lesson);
    rig.rest();
    assert!(!rig.ctx.has_requested_repaint(), "idle but still repainting");

    let first = rig.app.session.cells.len();
    rig.type_along(first, 0.18, 0);
    assert_eq!(rig.app.screen, Screen::Practice, "lessons flow on");
    assert!(rig.app.finished.as_ref().is_some_and(|f| f.recorded && f.outcome.wpm > 40.0));
    for _ in 0..12 {
        rig.type_along(400, 0.18, 0);
    }
    assert!(rig.app.open > lesson::START, "good lessons open letters");

    assert!(summary(&rig.app.store).contains("1 day in a row"));

    // The next launch picks up where this one left off.
    let (open, dir) = (rig.app.open, rig.dir.clone());
    drop(rig);
    assert_eq!(Rig::at(&dir, french()).app.open, open);
}

#[test]
fn tests_end_on_a_result() {
    let _turn = take_turn();
    let mut rig = Rig::new("results", french());
    rig.app.set_mode("time 15");
    rig.type_along(2000, 0.15, 12);
    assert_eq!(rig.app.screen, Screen::Result);
    rig.text(" ");
    rig.press(Key::Space);
    assert_eq!(rig.app.screen, Screen::Result, "keys still in flight don't skip the result");
    rig.point(500.0, 400.0);
    rig.rest();
    rig.press(Key::Enter);
    assert_eq!(rig.app.screen, Screen::Practice);
}

#[test]
fn mashing_is_not_a_record() {
    let _turn = take_turn();
    let mut rig = Rig::new("mashing", french());
    rig.app.set_mode("words 10");
    while rig.app.screen != Screen::Result {
        rig.time += 0.05;
        let space = rig.app.session.expected() == Some(' ');
        rig.text(if space { " " } else { "#" });
    }
    assert!(rig.app.store.runs.is_empty());
    assert_eq!(summary(&rig.app.store), "");
    rig.rest();
}

#[test]
fn every_screen_is_in_french() {
    let _turn = take_turn();
    let mut rig = Rig::new("french", french());
    rig.type_along(400, 0.18, 0);
    for (w, h) in [(480.0, 360.0), (1040.0, 720.0)] {
        rig.size = vec2(w, h);
        rig.rest();
    }
    rig.press(Key::Tab);
    rig.text("?");
    assert!(rig.app.help && !rig.app.session.running(), "? helps without starting the text");
    rig.rest();
    rig.press(Key::Escape);
    rig.press(Key::F2);
    for (x, y) in [(500.0, 250.0), (400.0, 470.0), (420.0, 510.0)] {
        rig.point(x, y);
        rig.rest();
    }
    rig.press(Key::F2);
    rig.app.set_mode("words 10");
    rig.type_along(400, 0.2, 0);
    rig.rest();
    visit_every_menu_page(&mut rig);
    assert_eq!(i18n::missing(), Vec::<&str>::new(), "strings without French");
}

/// Leaving a page puts the previewed setting back.
fn visit_every_menu_page(rig: &mut Rig) {
    let before = rig.app.store.config.clone();
    rig.press(Key::Escape);
    for page in 0..8 {
        rig.press(Key::Home);
        for _ in 0..page {
            rig.press(Key::ArrowDown);
        }
        rig.press(Key::Enter);
        rig.press(Key::ArrowDown);
        rig.rest();
        rig.press(Key::Escape);
    }
    assert_eq!(rig.app.store.config, before);
    rig.press(Key::Escape);
    assert!(rig.app.menu.is_none());
}

#[test]
fn a_theme_is_found_by_typing_its_name() {
    let _turn = take_turn();
    let mut rig = Rig::new("themes", french());
    rig.press(Key::Escape);
    rig.text("nothing like it");
    rig.rest();
    for _ in 0.."nothing like it".len() {
        rig.press(Key::Backspace);
    }
    rig.text("theme");
    rig.press(Key::Enter);
    rig.text("olivia");
    rig.press(Key::Enter);
    rig.press(Key::Escape);
    assert!(rig.app.menu.is_none());
    rig.rest();
    assert_eq!(rig.app.store.config.theme, "olivia");
    assert_eq!(rig.app.colors, Palette::built_in("olivia").unwrap());
}

#[test]
fn the_desktop_is_followed_live() {
    let _turn = take_turn();
    let mut rig = Rig::new("live", french());
    assert_eq!(state(&rig), ("azerty", "fr", false));
    *rig.desktop.lock().unwrap() = Desktop::default();
    rig.rest();
    assert!(!i18n::in_french());
    assert_eq!(state(&rig), ("qwerty", "en", false));
}
