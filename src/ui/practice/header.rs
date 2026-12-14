//! The top line: modes, lengths and stats.

use eframe::egui::{Align2, Rect, Stroke, Ui, pos2, vec2};

use crate::app::{App, Screen};
use crate::system::i18n::tr;
use crate::typing::Mode;
use crate::ui::draw::{Links, text};

const WIDE: f32 = 700.0;

impl App {
    pub fn draw_header(&mut self, ui: &Ui, (left, width): (f32, f32), alpha: f32) {
        let mut at = pos2(left, ui.max_rect().top() + 34.0);
        if width > WIDE {
            at.x = self.draw_name(ui, at, alpha);
        }
        if alpha < 0.05 {
            return;
        }
        let mut links = Links { ui, colors: self.colors, alpha, at };
        let mut mode = self.pick_mode(&mut links);
        if self.session.mode != Mode::Lesson {
            mode = self.pick_length(&mut links).or(mode);
            if !self.material.is_code() {
                self.toggle_punctuation(&mut links, width);
            }
        }
        if links.add_at_right(tr("stats"), left + width) {
            self.screen = Screen::Stats;
        }
        if let Some(mode) = mode {
            self.set_mode(&mode);
        }
    }

    /// Returns where the next thing goes.
    fn draw_name(&self, ui: &Ui, at: eframe::egui::Pos2, alpha: f32) -> f32 {
        let alpha = 0.35 + 0.65 * alpha;
        let ink = self.colors.fg.gamma_multiply(alpha);
        let name = text(ui.painter(), at, Align2::LEFT_CENTER, "frappe", 18.0, ink);
        let caret = Rect::from_min_size(pos2(name.right() + 3.0, at.y - 9.0), vec2(2.5, 18.0));
        ui.painter().rect_filled(caret, 1.0, self.colors.accent.gamma_multiply(alpha));
        caret.right() + 36.0
    }

    fn pick_mode(&self, links: &mut Links) -> Option<String> {
        let mode = self.session.mode;
        let modes = [
            ("lesson", mode == Mode::Lesson, "lesson"),
            ("time", matches!(mode, Mode::Time(_)), "time 30"),
            ("words", matches!(mode, Mode::Words(_)), "words 25"),
        ];
        let mut picked = None;
        for (label, on, value) in modes {
            if links.add(tr(label), on, 18.0) && !on {
                picked = Some(value.to_string());
            }
        }
        picked
    }

    fn pick_length(&self, links: &mut Links) -> Option<String> {
        let (kind, lengths, current) = match self.session.mode {
            Mode::Lesson => return None,
            Mode::Time(n) => ("time", [15, 30, 60, 120], n),
            Mode::Words(n) => ("words", [10, 25, 50, 100], n),
        };
        let stroke = Stroke::new(1.0, self.colors.sub.gamma_multiply(0.5 * links.alpha));
        let y = links.at.y;
        links.ui.painter().vline(links.at.x + 2.0, (y - 8.0)..=(y + 8.0), stroke);
        links.at.x += 22.0;

        let mut picked = None;
        for n in lengths {
            if links.add(&n.to_string(), n == current, 16.0) {
                picked = Some(format!("{kind} {n}"));
            }
        }
        picked
    }

    fn toggle_punctuation(&mut self, links: &mut Links, width: f32) {
        let label = if width > WIDE { tr("punctuation") } else { ".," };
        links.at.x += 8.0;
        if links.add(label, self.store.config.punctuation, 0.0) {
            self.store.config.punctuation ^= true;
            self.store.save_config();
            self.restart();
        }
    }
}
