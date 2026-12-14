//! One quiet line above the text: progress while typing, the last lesson before.

use eframe::egui::{Align2, Color32, Painter, Pos2, Ui, pos2};

use crate::app::{App, Finished};
use crate::system::i18n::{decimal, fill, tr};
use crate::typing::Mode;
use crate::ui::draw::text;

impl App {
    pub(super) fn draw_status(&self, ui: &Ui, at: Pos2, width: f32) {
        let painter = ui.painter();
        if self.session.running() && self.session.elapsed(self.now) > 0.0 {
            let label = self.progress_label();
            text(painter, at, Align2::LEFT_CENTER, label, 18.0, self.colors.accent);
            return;
        }
        let quiet = self.colors.sub;
        if self.input.emulated && width > 700.0 {
            let label = fill("typing as %1, whatever your system's layout", &self.layout.name);
            let right = pos2(at.x + width, at.y);
            text(painter, right, Align2::RIGHT_CENTER, label, 12.0, quiet);
        }
        let note = match &self.finished {
            _ if self.session.mode != Mode::Lesson => return,
            Some(last) if last.recorded => return self.draw_last(painter, at, width, last),
            Some(_) => "Not recorded: too many mistakes",
            None => "Start typing. Your speed doesn't matter yet.",
        };
        text(painter, at, Align2::LEFT_CENTER, tr(note), 14.0, quiet);
    }

    fn progress_label(&self) -> String {
        match self.session.remaining(self.now) {
            Some(left) => left.ceil().to_string(),
            None => {
                let (done, total) = self.session.words_done();
                format!("{done}/{total}")
            }
        }
    }

    /// The last lesson: speed, change, accuracy and new characters, in a row.
    fn draw_last(&self, painter: &Painter, at: Pos2, width: f32, last: &Finished) {
        let colors = &self.colors;
        let mut x = at.x;
        let mut add = |label: String, ink: Color32| {
            let place = pos2(x, at.y);
            x = text(painter, place, Align2::LEFT_CENTER, label, 14.0, ink).right();
        };
        add(format!("{:.0} {}", last.outcome.wpm, tr("wpm")), colors.fg);
        if let Some(change) = last.change {
            add(format!("  {}", signed(change)), colors.sub);
        }
        add(format!("   {:.0} %", last.outcome.accuracy), colors.sub);
        if !last.opened.is_empty() && width > 500.0 {
            let letters: Vec<String> = last.opened.iter().map(char::to_string).collect();
            add(format!("   {}", fill("new: %1", letters.join(" "))), colors.accent);
        }
    }
}

pub fn signed(change: f32) -> String {
    let sign = if change >= 0.0 { "+" } else { "−" };
    format!("{sign}{}", decimal(change.abs()))
}
