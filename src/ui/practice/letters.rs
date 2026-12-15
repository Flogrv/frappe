//! The characters lessons teach: how well each open one is known, and the one
//! this lesson leans on.

use eframe::egui::{Align2, Id, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};

use crate::app::App;
use crate::system::i18n::tr;
use crate::system::store::KeyStat;
use crate::typing::lesson;
use crate::ui::draw::{self, text};
use crate::ui::theme::mix;

impl App {
    pub(super) fn draw_letters(&self, ui: &Ui, at: Pos2, width: f32) {
        let alphabet = self.material.alphabet();
        let count = alphabet.len() as f32;
        let step = (width / count).min(28.0);
        let start = at.x + (width - step * count) / 2.0;
        let keys = self.store.progress.get(self.subject.id).map(|progress| &progress.keys);
        for (i, &letter) in alphabet.iter().enumerate() {
            let min = pos2(start + i as f32 * step, at.y);
            let rect = Rect::from_min_size(min, vec2(step - 3.0, 28.0));
            let stat = keys.and_then(|keys| keys.get(&letter));
            let open = i < self.open;
            self.draw_letter(ui, rect, letter, open);
            if open {
                self.draw_confidence(ui, rect, stat);
            }
            if ui.interact(rect, Id::unique(("letter", i)), Sense::HOVER).hovered() {
                let label = describe(letter, stat, open);
                let below = rect.left_bottom() + vec2(0.0, 8.0);
                draw::tooltip(ui, below, &label, &self.colors, self.corners);
            }
        }
    }

    fn draw_letter(&self, ui: &Ui, rect: Rect, letter: char, open: bool) {
        let ink = match open {
            true if self.focus == Some(letter) => self.colors.accent,
            true => self.colors.fg,
            false => mix(self.colors.bg, self.colors.sub, 0.68),
        };
        if self.focus == Some(letter) {
            ui.painter().rect_filled(
                rect.translate(vec2(0.0, -2.0)),
                5.0,
                self.colors.accent.gamma_multiply(0.13),
            );
        }
        let at = rect.center() - vec2(0.0, 3.0);
        text(ui.painter(), at, Align2::CENTER_CENTER, letter, 15.0, ink);
    }

    /// A bar that fills as the letter reaches the target speed.
    fn draw_confidence(&self, ui: &Ui, rect: Rect, stat: Option<&KeyStat>) {
        let known = lesson::confidence(stat, self.target()).min(1.0);
        let bar = rect.shrink2(vec2((rect.width() * 0.16).min(4.0), 2.0));
        let track = Stroke::new(2.0, mix(self.colors.bg, self.colors.fg, 0.14));
        ui.painter().hline(bar.x_range(), bar.bottom(), track);
        if known > 0.0 {
            let end = bar.left() + bar.width() * known;
            let stroke = Stroke::new(2.0, self.colors.accent);
            ui.painter().hline(bar.left()..=end, bar.bottom(), stroke);
        }
    }
}

fn describe(letter: char, stat: Option<&KeyStat>, open: bool) -> String {
    match stat.filter(|stat| stat.hits > 0) {
        Some(stat) => {
            let speed = (12_000.0 / stat.ms.max(1.0)).round();
            let accuracy = 100.0 * (1.0 - stat.slip);
            format!("{letter}  {speed} {}  {accuracy:.0} %", tr("wpm"))
        }
        None if open => format!("{letter}  {}", tr("not typed yet")),
        None => format!("{letter}  {}", tr("not open yet")),
    }
}
