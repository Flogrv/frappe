//! How a test went.

use eframe::egui::{Align2, Rect, Ui, vec2};

use super::chart::Chart;
use super::draw::{self, Figure, text};
use super::icon::Icon;
use super::practice::signed;
use super::theme::mix;
use crate::app::{App, Finished};
use crate::system::i18n::{fill, tr};
use crate::typing::Mode;
use crate::typing::Outcome;

impl App {
    pub fn draw_result(&mut self, ui: &mut Ui) {
        let screen = ui.max_rect();
        self.draw_header(ui, draw::column(screen, 980.0), 1.0);
        self.draw_footer(ui, 1.0);
        let Some(finished) = &self.finished else { return };

        let (_, width) = draw::column(screen, 880.0);
        let height = (screen.height() - 202.0).clamp(154.0, 480.0);
        let block = Rect::from_center_size(screen.center() - vec2(0.0, 14.0), vec2(width, height));
        draw::panel(ui.painter(), block, &self.colors, self.corners);
        let area = block.shrink2(vec2((width * 0.04).min(32.0), 0.0));
        self.draw_headline(ui, area, finished);
        let details = area.with_min_y(block.bottom() - 57.0);
        self.draw_details(ui, details, &finished.outcome);
        if height > 265.0 {
            self.draw_pace(
                ui,
                area.with_min_y(area.top() + 134.0).with_max_y(details.top() - 14.0),
                &finished.outcome,
            );
        }
        self.result_actions(ui, block);
    }

    fn draw_headline(&self, ui: &Ui, area: Rect, finished: &Finished) {
        let c = &self.colors;
        let lost = self.session.lost();
        let ink = if lost { c.error } else { c.accent };
        let message = if lost {
            tr("Out of lives").to_string()
        } else {
            note(finished).unwrap_or_else(|| tr("Test complete").to_string())
        };
        let compact = area.height() <= 265.0;
        let size = if compact { 28.0 } else { (area.width() / 12.0).min(54.0) };
        text(ui.painter(), area.min + vec2(0.0, 18.0), Align2::LEFT_CENTER, message, 13.0, ink);
        let o = &finished.outcome;
        let values = [
            (format!("{:.0}", o.wpm), "wpm", ink),
            (format!("{:.0}%", o.accuracy), "accuracy", c.fg),
            (format!("×{}", self.session.peak_combo), "best combo", c.fg),
        ];
        for (i, (value, label, ink)) in values.into_iter().enumerate() {
            let at = area.min + vec2(i as f32 * area.width() / 3.0, 28.0);
            Figure { value, label, ink, size }.draw(ui.painter(), at, c);
        }
    }

    fn result_actions(&mut self, ui: &Ui, block: Rect) {
        let at = block.center_bottom() + vec2(0.0, 36.0);
        let retry = Rect::from_center_size(at - vec2(97.0, 0.0), vec2(180.0, 38.0));
        if self.result_button(ui, retry, tr("Retry this text"), true) {
            self.retry();
        }
        if self.session.mode != Mode::Daily {
            let next = retry.translate(vec2(194.0, 0.0));
            if self.result_button(ui, next, tr("New text"), false) {
                self.restart();
            }
        } else {
            let stats = retry.translate(vec2(194.0, 0.0));
            if self.result_button(ui, stats, tr("Stats"), false) {
                self.screen = crate::app::Screen::Stats;
            }
        }
    }

    fn result_button(&self, ui: &Ui, rect: Rect, label: &str, retry: bool) -> bool {
        let c = self.colors;
        let response = draw::hit(ui, rect, ("result", retry));
        let primary = retry == (self.session.mode == Mode::Daily || self.session.lost());
        let (mut fill, ink) = if primary { (c.accent, c.on_accent()) } else { (c.panel, c.fg) };
        if response.hovered() {
            fill = mix(fill, ink, 0.12);
        }
        ui.painter().rect_filled(rect, 9.0, fill);
        let mut at = rect.center();
        if retry {
            Icon::Retry.draw(ui.painter(), rect.left_center() + vec2(21.0, 0.0), ink);
            at.x += 10.0;
        }
        text(ui.painter(), at, Align2::CENTER_CENTER, label, 13.0, ink);
        response.clicked()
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
        let raw = if rect.width() < 475.0 { "raw" } else { "raw speed" };
        let details = [
            (format!("{:.0}", outcome.raw), raw),
            (format!("{:.0}%", outcome.consistency), "evenness"),
            (format!("{:.0} s", outcome.seconds), "time"),
            (outcome.wrong.to_string(), "mistakes"),
        ];
        let cell = rect.width() / details.len() as f32;
        for (i, (value, label)) in details.into_iter().enumerate() {
            let at = rect.min + vec2(cell * i as f32, 0.0);
            let figure = Figure { value, label, size: 19.0, ink: self.colors.fg };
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
