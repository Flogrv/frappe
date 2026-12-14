//! How a test went.

use eframe::egui::{Align2, Rect, Ui, pos2, vec2};

use super::chart::Chart;
use super::draw::{self, Figure, centered, text};
use super::practice::signed;
use crate::app::{App, Finished};
use crate::system::i18n::{fill, tr};
use crate::typing::Outcome;

impl App {
    pub fn draw_result(&mut self, ui: &mut Ui) {
        let screen = ui.max_rect();
        self.draw_header(ui, draw::column(screen, 980.0), 1.0);
        self.draw_footer(ui, 1.0);
        let Some(finished) = &self.finished else { return };

        let (left, width) = draw::column(screen, 860.0);
        let chart_height = (screen.height() - 390.0).clamp(90.0, 260.0);
        let top = centered(screen, vec2(width, 220.0 + chart_height)).top() + 14.0;
        let block = Rect::from_min_size(pos2(left, top), vec2(width, 220.0 + chart_height));
        self.draw_headline(ui, block, finished);
        let plot = Rect::from_min_size(pos2(left, top + 124.0), vec2(width, chart_height));
        self.draw_pace(ui, plot, &finished.outcome);
        let below = Rect::from_min_size(pos2(left, plot.bottom() + 18.0), vec2(width, 60.0));
        self.draw_details(ui, below, &finished.outcome);
    }

    /// Speed and accuracy, large, with a word on how they compare.
    fn draw_headline(&self, ui: &Ui, block: Rect, finished: &Finished) {
        let (painter, colors) = (ui.painter(), &self.colors);
        let second = block.left() + (block.width() * 0.36).max(190.0);
        let Outcome { wpm, accuracy, .. } = finished.outcome;
        let big = |value, label, ink| Figure { value, label, size: 68.0, ink };
        let speed = big(format!("{wpm:.0}"), "words per minute", colors.accent);
        speed.draw(painter, block.min, colors);
        let accuracy = big(format!("{accuracy:.0}%"), "accuracy", colors.fg);
        accuracy.draw(painter, pos2(second, block.top()), colors);

        let Some(note) = note(finished) else { return };
        let ink = if finished.best { colors.accent } else { colors.sub };
        let (at, anchor) = if block.right() - second > 420.0 {
            (pos2(block.right(), block.top() + 46.0), Align2::RIGHT_CENTER)
        } else {
            (pos2(block.left(), block.top() - 14.0), Align2::LEFT_CENTER)
        };
        text(painter, at, anchor, note, 14.0, ink);
    }

    /// Speed second by second.
    fn draw_pace(&self, ui: &Ui, plot: Rect, outcome: &Outcome) {
        let tip = |i: usize| {
            let speed = outcome.pace.get(i).copied().unwrap_or(0.0);
            let mut label = format!("{} s\n{speed:.0} {}", i + 1, tr("wpm"));
            if let Some(slips) = outcome.slips.get(i).filter(|slips| **slips > 0) {
                label += &format!("\n{}", fill("mistakes: %1", slips));
            }
            label
        };
        Chart {
            colors: self.colors,
            corners: self.corners,
            line: &outcome.pace,
            dots: &[],
            slips: &outcome.slips,
            tip: &tip,
            ends: ["1 s".into(), format!("{} s", outcome.pace.len())],
        }
        .draw(ui, plot);
    }

    fn draw_details(&self, ui: &Ui, rect: Rect, outcome: &Outcome) {
        let details = [
            (format!("{:.0}", outcome.raw), "raw speed"),
            (format!("{:.0}%", outcome.consistency), "evenness"),
            (format!("{:.0} s", outcome.seconds), "time"),
            (outcome.wrong.to_string(), "mistakes"),
        ];
        let cell = rect.width() / details.len() as f32;
        for (i, (value, label)) in details.into_iter().enumerate() {
            let at = rect.min + vec2(cell * i as f32, 0.0);
            let figure = Figure { value, label, size: 22.0, ink: self.colors.fg };
            figure.draw(ui.painter(), at, &self.colors);
        }
    }
}

fn note(finished: &Finished) -> Option<String> {
    if !finished.recorded {
        Some(tr("Not recorded: too many mistakes").into())
    } else if finished.best {
        Some(tr("Your best so far").into())
    } else {
        finished.change.map(|change| fill("%1 on your average", signed(change)))
    }
}
