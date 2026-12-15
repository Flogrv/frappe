//! How it's going: the headline numbers, speed over time, and every key.

use eframe::egui::{Align2, Id, Rect, Sense, Ui, pos2, vec2};

use super::chart::Chart;
use super::draw::{self, Figure, Links, text};
use super::keys::{self, Cap, Drawn, Keyboard};
use super::theme::{contrast, mix};
use crate::app::App;
use crate::keyboard::accents;
use crate::system::i18n::{duration, fill, tr};
use crate::system::store::{KeyStat, Run};
use crate::typing::lesson;

/// How many runs the chart goes back.
const SHOWN: usize = 100;

/// The mean of each value and up to nine before it.
pub fn smooth(values: &[f32]) -> Vec<f32> {
    let mean = |window: &[f32]| window.iter().sum::<f32>() / window.len() as f32;
    (0..values.len()).map(|i| mean(&values[i.saturating_sub(9)..=i])).collect()
}

impl App {
    pub fn draw_stats(&mut self, ui: &mut Ui) {
        let screen = ui.max_rect();
        let (left, width) = draw::column(screen, 980.0);
        self.draw_footer(ui, 1.0);
        self.draw_stats_header(ui, left, width);
        let runs = self.stats_runs();
        if runs.is_empty() {
            let note = tr("Finish a run to see your stats here.");
            let ink = self.colors.sub;
            text(ui.painter(), screen.center(), Align2::CENTER_CENTER, note, 15.0, ink);
            return;
        }
        let y = self.draw_figures(ui, &runs, left, width);

        // Share what is left between the chart and the keyboard.
        let unit = (width / keys::COLUMNS).min(46.0).min((screen.bottom() - y - 260.0) / 5.0);
        let below = if unit >= 22.0 { unit * keys::ROWS + 44.0 } else { 0.0 };
        let bottom = (screen.bottom() - 56.0 - below).max(y + 90.0);
        self.draw_speed(ui, &runs, Rect::from_min_max(pos2(left, y), pos2(left + width, bottom)));
        if unit >= 22.0 {
            self.draw_known_keys(ui, pos2(left, bottom + 16.0), unit);
        }
    }

    fn stats_runs(&self) -> Vec<&Run> {
        let mode = self.run_mode();
        self.store
            .runs
            .iter()
            .filter(|run| {
                run.words == self.subject.id
                    && (!self.store.config.stats_this_mode || run.mode == mode)
            })
            .collect()
    }

    fn draw_stats_header(&mut self, ui: &Ui, left: f32, width: f32) {
        let at = pos2(left, ui.max_rect().top() + 34.0);
        let title = format!("{} · {}", tr("stats"), self.subject.name);
        text(ui.painter(), at, Align2::LEFT_CENTER, title, 18.0, self.colors.fg);
        let mut links = Links { ui, colors: self.colors, alpha: 1.0, at };
        links.at.x = left + width * 0.48;
        if links.add(tr("All"), !self.store.config.stats_this_mode, 20.0) {
            self.store.config.stats_this_mode = false;
            self.store.save_config();
        }
        if links.add(tr("This mode"), self.store.config.stats_this_mode, 0.0) {
            self.store.config.stats_this_mode = true;
            self.store.save_config();
        }
        if links.add_at_right(tr("back"), left + width) {
            self.leave_stats();
        }
    }

    /// Returns where the next part starts.
    fn draw_figures(&self, ui: &Ui, runs: &[&Run], left: f32, width: f32) -> f32 {
        let figures = self.figures(runs);
        let per_row = if width < 760.0 { 3 } else { 6 };
        let cell = vec2(width / per_row as f32, 64.0);
        let panel = Rect::from_min_size(
            pos2(left, ui.max_rect().top() + 62.0),
            vec2(width, cell.y * (6 / per_row) as f32 + 8.0),
        );
        draw::panel(ui.painter(), panel, &self.colors, self.corners);
        let top = ui.max_rect().top() + 74.0;
        for (i, (value, label)) in figures.into_iter().enumerate() {
            let place = vec2((i % per_row) as f32, (i / per_row) as f32);
            let ink = if i == 0 { self.colors.accent } else { self.colors.fg };
            let figure = Figure { value, label, size: 26.0, ink };
            figure.draw(ui.painter(), pos2(left + 12.0, top) + place * cell, &self.colors);
        }
        top + cell.y * (6 / per_row) as f32 + 18.0
    }

    fn figures(&self, runs: &[&Run]) -> [(String, &'static str); 6] {
        let recent = &runs[runs.len().saturating_sub(10)..];
        let mean = |get: fn(&Run) -> f32| {
            recent.iter().map(|run| get(run)).sum::<f32>() / recent.len() as f32
        };
        let best = runs.iter().map(|run| run.wpm).fold(0.0, f32::max);
        [
            (format!("{:.0}", mean(|run| run.wpm)), "average wpm"),
            (format!("{best:.0}"), "best wpm"),
            (format!("{:.0}%", mean(|run| run.accuracy)), "accuracy"),
            (duration(runs.iter().map(|run| run.seconds).sum()), "time typed"),
            (runs.len().to_string(), "runs"),
            (self.store.streak(self.today()).to_string(), "days in a row"),
        ]
    }

    /// A title with a quieter note after it.
    fn draw_title(&self, ui: &Ui, at: eframe::egui::Pos2, title: &'static str, note: &str) {
        let painter = ui.painter();
        let end = text(painter, at, Align2::LEFT_CENTER, tr(title), 13.0, self.colors.fg).right();
        text(painter, pos2(end + 14.0, at.y), Align2::LEFT_CENTER, note, 12.0, self.colors.sub);
    }

    fn draw_speed(&self, ui: &Ui, runs: &[&Run], rect: Rect) {
        let note = tr("a dot per run, and the average of the last 10");
        self.draw_title(ui, rect.min, "Speed", note);
        let speeds: Vec<f32> = runs.iter().map(|run| run.wpm).collect();
        let from = speeds.len().saturating_sub(SHOWN);
        let line = smooth(&speeds);
        let tip = |i: usize| {
            let Run { wpm, accuracy, .. } = runs[from + i];
            let average = fill("average %1", format!("{:.0}", line[from + i]));
            format!("{wpm:.0} {}  {accuracy:.0} %\n{average}", tr("wpm"))
        };
        Chart {
            colors: self.colors,
            corners: self.corners,
            line: &line[from..],
            dots: &speeds[from..],
            slips: &[],
            tip: &tip,
            ends: [fill("run %1", from + 1), fill("run %1", runs.len())],
        }
        .draw(ui, rect.with_min_y(rect.top() + 22.0));
    }

    fn draw_known_keys(&self, ui: &Ui, at: eframe::egui::Pos2, unit: f32) {
        let note = fill("fuller color is closer to %1 wpm", self.target());
        self.draw_title(ui, at, "Keys", &note);
        let size = vec2(keys::COLUMNS, keys::ROWS) * unit;
        let origin = pos2(ui.max_rect().center().x - size.x / 2.0, at.y + 18.0);
        let quiet = mix(self.colors.bg, self.colors.panel, 0.6);
        let drawn = Keyboard {
            layout: self.layout,
            colors: self.colors,
            corners: self.corners,
            ghost: &|_| quiet,
            cap: &|_, _, characters| self.known_cap(characters),
        }
        .draw(ui.painter(), Rect::from_min_size(origin, size));
        for key in drawn {
            self.draw_key_tip(ui, key);
        }
    }

    /// The first character on a key that has been practiced, and how it goes.
    fn practiced(&self, characters: &[char; 4]) -> Option<(char, KeyStat)> {
        let known = &self.store.progress.get(self.subject.id)?.keys;
        characters.iter().find_map(|ch| {
            let stat = known.get(ch).filter(|stat| stat.hits > 0)?;
            Some((*ch, *stat))
        })
    }

    fn known_cap(&self, characters: &[char; 4]) -> Cap {
        let colors = &self.colors;
        let Some((ch, stat)) = self.practiced(characters) else {
            let ink = mix(colors.bg, colors.sub, 0.6);
            return Cap { fill: colors.panel, ink, label: accents::printed(characters[0]) };
        };
        let known = lesson::confidence(Some(&stat), self.target()).clamp(0.0, 1.0);
        let fill = mix(colors.panel, colors.accent, 0.12 + 0.88 * known);
        let light = contrast(colors.fg, fill) >= contrast(colors.bg, fill);
        Cap { fill, ink: if light { colors.fg } else { colors.bg }, label: ch }
    }

    fn draw_key_tip(&self, ui: &Ui, (key, row, col): Drawn) {
        if !ui.interact(key, Id::unique(("cap", row, col)), Sense::HOVER).hovered() {
            return;
        }
        let Some((ch, stat)) = self.practiced(&self.layout.rows()[row][col]) else { return };
        let speed = 12_000.0 / stat.ms.max(1.0);
        let accuracy = 100.0 * (1.0 - stat.slip);
        let label = format!(
            "{ch}   {speed:.0} {}\n{:.0} ms   {accuracy:.0} %\n{}",
            tr("wpm"),
            stat.ms,
            fill("typed %1 times", stat.hits)
        );
        draw::tooltip(ui, key.right_top(), &label, &self.colors, self.corners);
    }
}
