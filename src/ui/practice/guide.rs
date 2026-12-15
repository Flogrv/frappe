//! The keyboard under the text: pressed keys light up, and lessons show the
//! next key and the finger that types it.

use eframe::egui::{Align2, Color32, Rect, Ui, pos2};

use crate::app::App;
use crate::keyboard::{Press, SPACE_ROW, accents};
use crate::system::i18n::tr;
use crate::ui::draw::text;
use crate::ui::keys::{Cap, Ghost, Keyboard};
use crate::ui::theme::mix;

/// How long a key glows after it is let go.
const GLOW: f32 = 0.22;

/// The keys to press next. Empty outside lessons.
struct Guide {
    on: bool,
    enter: bool,
    steps: Vec<Press>,
    /// Whether the key to press with Shift is under the left hand.
    shift_for_left: Option<bool>,
}

impl App {
    /// Returns whether a key is still glowing.
    pub(super) fn draw_keyboard(&self, ui: &Ui, rect: Rect, lesson: bool) -> bool {
        let expected = self.session.expected().filter(|_| lesson || self.store.config.guide);
        let steps = expected.map(|ch| self.layout.locate(ch)).unwrap_or_default();
        let shifted = steps.iter().find(|step| step.shift);
        let shift_for_left = shifted.map(|step| self.layout.finger(*step).is_left());
        let guide = Guide { on: lesson, enter: expected == Some('\n'), steps, shift_for_left };
        Keyboard {
            layout: self.layout,
            colors: self.colors,
            corners: self.corners,
            ghost: &|ghost| self.ghost_color(ghost, &guide),
            cap: &|row, col, characters| self.cap((row, col), characters, &guide),
        }
        .draw(ui.painter(), rect);
        self.draw_fingers(ui, rect, &guide.steps);
        self.input.keys.keys().any(|&key| (0.001..0.999).contains(&self.glow(key)))
    }

    /// 1 while a key is held, then down to 0.
    fn glow(&self, key: (usize, usize)) -> f32 {
        match self.input.keys.get(&key) {
            Some((true, _)) => 1.0,
            Some((false, _)) if !self.store.config.motion => 0.0,
            Some((false, at)) => 1.0 - ((self.now - at) as f32 / GLOW).clamp(0.0, 1.0),
            None => 0.0,
        }
    }

    fn next_color(&self) -> Color32 {
        self.colors.accent
    }

    fn ghost_color(&self, ghost: Ghost, guide: &Guide) -> Color32 {
        match ghost {
            Ghost::Enter if guide.enter => self.next_color(),
            Ghost::Space => {
                let next = guide.steps.first().is_some_and(|step| step.row == SPACE_ROW);
                let fill = if next { self.next_color() } else { self.colors.panel };
                mix(fill, self.colors.accent, self.glow((SPACE_ROW, 0)) * 0.6)
            }
            // Shift goes to the hand that isn't typing the key.
            Ghost::LeftShift if guide.shift_for_left == Some(false) => self.next_color(),
            Ghost::RightShift if guide.shift_for_left == Some(true) => self.next_color(),
            _ => mix(self.colors.bg, self.colors.panel, 0.6),
        }
    }

    fn cap(&self, key: (usize, usize), characters: &[char; 4], guide: &Guide) -> Cap {
        let colors = &self.colors;
        let light = self.glow(key);
        let step = guide.steps.iter().find(|step| (step.row, step.col) == key);
        // In a lesson, keys that aren't open yet stay in the background.
        let allowed = |ch: &char| self.material.allows(self.open_characters(), *ch);
        let later = guide.on && !characters.iter().any(allowed);
        let (fill, ink) = match step {
            Some(_) => (self.next_color(), colors.on_accent()),
            None if later => (colors.panel, mix(colors.bg, colors.sub, 0.68)),
            None => (mix(colors.panel, colors.fg, 0.075), colors.fg),
        };
        let layer = step.map_or(0, |step| step.shift as usize + 2 * step.alt as usize);
        Cap {
            fill: mix(fill, colors.accent, light * 0.6),
            ink: mix(ink, colors.on_accent(), light),
            label: accents::printed(characters[layer]),
        }
    }

    /// Names the finger for the next key, or both keys of an accent.
    fn draw_fingers(&self, ui: &Ui, rect: Rect, steps: &[Press]) {
        let names: Vec<String> = steps.iter().map(|step| self.finger_label(*step)).collect();
        let label = names.join(&format!(", {} ", tr("then")));
        if label.chars().count() as f32 * 8.0 > rect.width() - 245.0 {
            return;
        }
        let at = pos2(rect.center().x, rect.bottom() + 16.0);
        text(ui.painter(), at, Align2::CENTER_CENTER, label, 13.0, self.colors.sub);
    }

    fn finger_label(&self, step: Press) -> String {
        let finger = tr(self.layout.finger(step).name());
        if step.alt { format!("AltGr + {finger}") } else { finger.to_string() }
    }
}
