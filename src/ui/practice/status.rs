//! Mode settings, live progress and the previous lesson.
use super::Stage;
use crate::app::{App, Finished};
use crate::system::i18n::{decimal, fill, tr};
use crate::typing::Mode;
use crate::ui::draw::{Links, text};
use crate::ui::icon::Icon;
use crate::ui::menu::Page;
use crate::ui::theme::mix;
use eframe::egui::{Align2, Pos2, Rect, Ui, pos2, vec2};

impl App {
    pub(super) fn draw_controls(&mut self, ui: &Ui, stage: &Stage) {
        let at = stage.panel.center_top() - vec2(0.0, 29.0);
        let width = stage.panel.width();
        match self.session.mode {
            Mode::Lesson => self.draw_letters(ui, at - vec2(width / 2.0, 15.0), width),
            Mode::Daily | Mode::Survival => {
                let hint = if self.session.mode == Mode::Daily {
                    tr("Correct each mistake and beat today's time.")
                } else {
                    tr("Three lives. Correct each mistake to continue.")
                };
                text(ui.painter(), at, Align2::CENTER_CENTER, hint, 13.0, self.colors.sub);
            }
            Mode::Time(n) => self.lengths(ui, at, "time", [15, 30, 60, 120], n),
            Mode::Words(n) => self.lengths(ui, at, "words", [10, 25, 50, 100], n),
        }
    }

    fn lengths(&mut self, ui: &Ui, mut at: Pos2, kind: &str, lengths: [u32; 4], current: u32) {
        let prose = !self.material.is_code();
        at.x -= if prose { 128.0 } else { 82.0 };
        let mut links = Links { ui, colors: self.colors, alpha: 1.0, at };
        for n in lengths {
            if links.add(&n.to_string(), n == current, 22.0) {
                self.set_mode(&format!("{kind} {n}"));
            }
        }
        if prose {
            links.at.x += 12.0;
            let config = &mut self.store.config;
            if links.add(".,", config.punctuation, 22.0) {
                config.punctuation ^= true;
            } else if links.add("123", config.numbers, 0.0) {
                config.numbers ^= true;
            } else {
                return;
            }
            self.store.save_config();
            self.restart();
        }
    }

    pub(super) fn draw_status(&self, ui: &Ui, stage: &Stage) {
        let panel = stage.panel.shrink2(vec2(stage.pad, 0.0));
        let at = panel.min + vec2(0.0, 27.0);
        let c = self.colors;
        let s = &self.session;
        let (label, progress) = self.progress_label();
        let end = text(ui.painter(), at, Align2::LEFT_CENTER, label, 15.0, c.accent).right();
        if s.mode == Mode::Survival {
            for i in 0..3 {
                let ink = if i < s.lives() { c.error } else { c.sub.gamma_multiply(0.35) };
                Icon::Heart.draw(ui.painter(), pos2(end + 22.0 + i as f32 * 22.0, at.y), ink);
            }
        }
        self.metrics(ui, pos2(panel.right(), at.y), panel.width());
        let bar = Rect::from_min_size(panel.min + vec2(0.0, 49.0), vec2(panel.width(), 3.0));
        ui.painter().rect_filled(bar, 2.0, mix(c.panel, c.sub, 0.21));
        ui.painter().rect_filled(
            bar.with_max_x(bar.left() + bar.width() * progress as f32),
            2.0,
            c.accent,
        );
    }

    fn progress_label(&self) -> (String, f64) {
        let s = &self.session;
        match s.remaining(self.now) {
            Some(left) => (
                format!("{} s", left.ceil()),
                self.session.elapsed(self.now) / (self.session.elapsed(self.now) + left),
            ),
            None => {
                let (done, total) = s.words_done();
                (
                    format!("{done}/{total} {}", tr("words")),
                    s.pos as f64 / s.cells.len().max(1) as f64,
                )
            }
        }
    }

    fn metrics(&self, ui: &Ui, at: Pos2, width: f32) {
        let s = &self.session;
        if s.running() {
            if self.store.config.live_stats {
                self.live(ui, at, width);
            }
            return;
        }
        let c = self.colors;
        let note = if let (Mode::Lesson, Some(last)) = (s.mode, &self.finished) {
            last_lesson(last, width)
        } else if self.input.emulated && width > 650.0 {
            fill("typing as %1, whatever your system's layout", &self.layout.name)
        } else if s.mode == Mode::Daily {
            self.daily_best().unwrap_or_else(|| tr("Type to start").into())
        } else {
            tr("Type to start").into()
        };
        text(ui.painter(), at, Align2::RIGHT_CENTER, note, 13.0, c.sub);
    }

    fn daily_best(&self) -> Option<String> {
        let today = self.today();
        let mode = self.run_mode();
        self.store
            .runs
            .iter()
            .filter(|r| r.day == today && r.mode == mode && r.words == self.subject.id)
            .map(|r| r.seconds)
            .min_by(f32::total_cmp)
            .map(|s| fill("Best today · %1 s", decimal(s)))
    }

    fn live(&self, ui: &Ui, mut at: Pos2, width: f32) {
        let s = &self.session;
        let c = self.colors;
        let speed = if s.elapsed(self.now) < 0.6 {
            "–".into()
        } else {
            format!("{:.0}", s.wpm(self.now))
        };
        let metrics = [
            (Icon::Target, format!("{:.0}%", s.accuracy())),
            (Icon::Timer, format!("{speed} {}", tr("wpm"))),
            (Icon::Bolt, format!("×{}", s.combo)),
        ];
        for (i, (icon, value)) in metrics.into_iter().enumerate() {
            if i == 2 && width < 560.0 {
                break;
            }
            let r = text(ui.painter(), at, Align2::RIGHT_CENTER, value, 14.0, c.fg);
            at.x = r.left() - 16.0;
            icon.draw(ui.painter(), at, if i == 2 { c.accent } else { c.sub });
            at.x -= 30.0;
        }
    }

    pub(super) fn draw_pickers(&mut self, ui: &Ui, rect: Rect, alpha: f32) {
        let at = rect.left_bottom() + vec2(0.0, 16.0);
        let mut links = Links { ui, colors: self.colors, alpha, at };
        if links.add(&format!("{} ▾", self.layout.name), false, 0.0) {
            self.open_picker(Page::Layout);
        }
        if links.add_at_right(&format!("{} ▾", self.subject.name), rect.right()) {
            self.open_picker(Page::Subject);
        }
    }
}

fn last_lesson(last: &Finished, width: f32) -> String {
    if !last.recorded {
        return tr("Not recorded: too many mistakes").into();
    }
    let mut label = format!("{:.0} {}  {:.0}%", last.outcome.wpm, tr("wpm"), last.outcome.accuracy);
    if !last.opened.is_empty() && width > 500.0 {
        label += &format!("   {}", fill("new: %1", last.opened.iter().collect::<String>()));
    } else if let Some(change) = last.change {
        label += &format!("  {}", signed(change));
    }
    label
}

pub fn signed(change: f32) -> String {
    let sign = if change >= 0.0 { "+" } else { "−" };
    format!("{sign}{}", decimal(change.abs()))
}
