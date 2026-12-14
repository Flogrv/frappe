//! Keys in: how they feel, what they mean, and what they type.

use std::collections::HashMap;

use eframe::egui::{self, Key, Modifiers, ViewportCommand};

use super::{App, Screen};
use crate::keyboard::{SPACE_ROW, accents};
use crate::system::audio::{KeySound, Sound};
use crate::ui::menu::{Menu, Page};

/// Keys pressed right after a test ends are still meant for the test.
const SETTLE: f64 = 0.9;

#[derive(Default)]
pub struct Input {
    /// The system types with another layout, so keys are read by position.
    pub emulated: bool,
    /// Keys on the keyboard: held, and when that last changed.
    pub keys: HashMap<(usize, usize), (bool, f64)>,
    /// The system's own text for a key already read by position.
    pub(super) swallow: bool,
    /// A dead key waiting for its letter.
    pub(super) dead: Option<char>,
}

pub(super) struct KeyPress {
    pub key: Key,
    pub physical: Key,
    pub pressed: bool,
    pub repeat: bool,
    pub modifiers: Modifiers,
}

type Place = Option<(usize, usize)>;

impl App {
    pub(super) fn key(&mut self, ctx: &egui::Context, press: KeyPress) {
        let place = self.layout.spot(press.physical);
        if !press.repeat {
            self.feel(&press, place);
        }
        if !press.pressed {
            return;
        }
        self.input.swallow = false;
        if press.key == Key::Q && press.modifiers.command {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else if press.key == Key::F1 {
            self.help = !self.help;
        } else if self.help {
            self.help = press.key != Key::Escape;
        } else if self.menu.is_some() {
            self.menu_key(ctx, press.key);
        } else if !self.shortcut(press.key) && self.screen == Screen::Practice {
            self.typing_key(ctx, &press, place);
        }
    }

    /// Lights up the key and plays its sound, whatever it means.
    fn feel(&mut self, press: &KeyPress, place: Place) {
        if let Some(place) = place {
            self.input.keys.insert(place, (press.pressed, self.now));
        }
        let (sound, pan) = match (press.physical, place) {
            (Key::Backspace, _) => (Sound::Back, 0.9),
            (Key::Enter, _) => (Sound::Enter, 0.9),
            (_, Some((SPACE_ROW, _))) => (Sound::Space, 0.0),
            (_, Some((row, col))) => (Sound::Key(row), col as f32 / 6.0 - 1.0),
            _ => return,
        };
        if !press.modifiers.command {
            self.sound(KeySound { sound, pressed: press.pressed, pan });
        }
    }

    pub(super) fn sound(&mut self, sound: KeySound) {
        let config = &self.store.config;
        self.audio.play(sound, &config.switch, config.volume, self.now);
    }

    /// Plays a few keys of a switch, as a taste of it.
    pub fn preview_switch(&mut self) {
        let keys = [Sound::Key(2), Sound::Key(1), Sound::Key(3), Sound::Space];
        self.pending.clear();
        for (i, sound) in keys.into_iter().enumerate() {
            let at = self.now + i as f64 * 0.13;
            self.pending.push((at, KeySound { sound, pressed: true, pan: 0.0 }));
            self.pending.push((at + 0.075, KeySound { sound, pressed: false, pan: 0.0 }));
        }
    }

    /// Keys that do something other than type. Returns whether this was one.
    fn shortcut(&mut self, key: Key) -> bool {
        match key {
            Key::Escape | Key::F2 if self.screen == Screen::Stats => self.leave_stats(),
            Key::Escape => self.menu = Some(Menu::root(&self.store.config)),
            Key::F2 => self.screen = Screen::Stats,
            Key::F3 => self.open_picker(Page::Layout),
            Key::F4 => self.open_picker(Page::Subject),
            Key::Tab => self.restart(),
            Key::Enter | Key::Space if self.screen == Screen::Result => {
                if self.settled() {
                    self.restart();
                }
            }
            _ => return false,
        }
        true
    }

    fn typing_key(&mut self, ctx: &egui::Context, press: &KeyPress, place: Place) {
        let Modifiers { command, shift, alt, .. } = press.modifiers;
        match press.key {
            Key::Backspace | Key::W if command => self.session.backspace_word(self.now),
            Key::Backspace => self.session.backspace(self.now),
            // Enter only counts where a line ends.
            Key::Enter if self.session.expected() == Some('\n') => self.text(ctx, "\n"),
            _ if self.input.emulated && !command => {
                if let Some(ch) = place.and_then(|place| self.layout.types(place, shift, alt)) {
                    self.type_by_position(ctx, ch);
                }
            }
            _ => {}
        }
    }

    fn type_by_position(&mut self, ctx: &egui::Context, ch: char) {
        self.input.swallow = true;
        if let Some(dead) = self.input.dead.take() {
            let typed = accents::compose(dead, ch).unwrap_or(ch);
            self.text(ctx, &typed.to_string());
        } else if accents::is_dead(ch) {
            self.input.dead = Some(ch);
        } else {
            self.text(ctx, &ch.to_string());
        }
    }

    pub fn leave_stats(&mut self) {
        self.screen = Screen::Practice;
        if self.session.finished() {
            self.restart();
        }
    }

    fn settled(&self) -> bool {
        self.finished.as_ref().is_none_or(|finished| self.now - finished.at > SETTLE)
    }

    pub(super) fn text(&mut self, ctx: &egui::Context, text: &str) {
        for ch in text.chars() {
            if self.help {
                self.help = ch != '?';
            } else if let Some(menu) = &mut self.menu {
                menu.type_char(ch);
            } else if self.screen == Screen::Practice && (ch != '?' || self.session.running()) {
                self.session.type_char(ch, self.now);
                if self.session.finished() {
                    self.finish();
                    return;
                }
            } else if ch == '?' {
                self.help = true;
            } else if matches!(ch, 'q' | 'Q') && self.settled() {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }
}
