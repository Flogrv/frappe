//! The typing screen.
mod guide;
mod header;
mod letters;
mod paper;
mod status;

use super::{draw, keys};
use crate::app::{App, wait};
use crate::typing::Mode;
use eframe::egui::{Pos2, Rect, Ui, pos2, vec2};

pub use paper::wrap;
pub use status::signed;

#[derive(Default)]
pub struct Glide {
    caret: Option<Pos2>,
    scroll: f32,
    chrome: Option<f32>,
    since: f64,
    pub fading: f32,
}

impl Glide {
    pub fn reset(&mut self, now: f64) {
        self.caret = None;
        self.scroll = 0.0;
        self.since = now;
    }
}

struct Stage {
    panel: Rect,
    pad: f32,
    text_size: f32,
    line_height: f32,
    lines: f32,
    unit: f32,
}

impl Stage {
    fn new(screen: Rect, app: &App) -> Self {
        let config = &app.store.config;
        let (left, width) = draw::column(screen, 980.0);
        let code = app.material.is_code() && app.session.mode != Mode::Lesson;
        let cap = if code || width < 620.0 { 22.0 } else { 34.0 };
        let cap = ((screen.height() - 248.0) / 5.16).clamp(16.0, cap);
        let text_size = (config.text_size as f32).clamp(16.0, cap);
        let line_height = (text_size * if code { 1.5 } else { 1.72 }).round();
        let lines = if code && screen.height() >= 590.0 { 5.0 } else { 3.0 };
        let height = 80.0 + line_height * lines;
        let space = screen.height() - 172.0 - height;
        let unit = (width / keys::COLUMNS).min(50.0).min((space - 60.0) / keys::ROWS).floor();
        let unit = if config.keyboard && unit >= 26.0 { unit } else { 0.0 };
        let below = if unit > 0.0 { unit * keys::ROWS + 60.0 } else { 0.0 };
        let top = screen.top() + 120.0 + (space - below) * 0.45;
        let panel = Rect::from_min_size(pos2(left, top), vec2(width, height));
        Self { panel, pad: (width * 0.036).min(32.0), text_size, line_height, lines, unit }
    }

    fn text(&self) -> Rect {
        let min = self.panel.min + vec2(self.pad, 60.0);
        Rect::from_min_size(
            min,
            vec2(self.panel.width() - 2.0 * self.pad, self.line_height * self.lines),
        )
    }

    fn keyboard(&self) -> Rect {
        let size = vec2(keys::COLUMNS, keys::ROWS) * self.unit;
        Rect::from_min_size(self.panel.center_bottom() + vec2(-size.x / 2.0, 28.0), size)
    }
}

impl App {
    pub fn draw_practice(&mut self, ui: &mut Ui, dt: f32) {
        let stage = Stage::new(ui.max_rect(), self);
        let lesson = self.session.mode == Mode::Lesson;
        let (chrome, mut busy) = self.fade_chrome(ui, dt);
        self.draw_header(ui, (stage.panel.left(), stage.panel.width()), chrome);
        let dt = if self.store.config.motion { dt } else { 2.0 };
        self.draw_controls(ui, &stage);
        draw::panel(ui.painter(), stage.panel, &self.colors, self.corners);
        self.draw_status(ui, &stage);
        busy |= self.draw_paper(ui, &stage, dt);
        if stage.unit > 0.0 {
            busy |= self.draw_keyboard(ui, stage.keyboard(), lesson);
            self.draw_pickers(ui, stage.keyboard(), chrome);
        }
        self.draw_footer(ui, chrome);
        if busy {
            ui.ctx().request_repaint();
        } else if self.session.running() && (!lesson || self.session.idle(self.now) < 3.1) {
            wait(ui.ctx(), 0.12);
        }
    }

    fn fade_chrome(&mut self, ui: &Ui, dt: f32) -> (f32, bool) {
        let moved = ui.ctx().input(|i| i.pointer.velocity().length() > 20.0);
        let left = 3.0 - self.session.idle(self.now);
        let dim = self.session.running() && !moved && left > 0.0 && self.store.config.motion;
        let goal = if dim { 0.64 } else { 1.0 };
        let chrome = self.glide.chrome.get_or_insert(goal);
        let changing = (*chrome - goal).abs() > 0.01;
        *chrome = if changing { approach(*chrome, goal, dt * 10.0) } else { goal };
        (*chrome, changing)
    }
}

fn approach(from: f32, goal: f32, speed: f32) -> f32 {
    from + (goal - from) * (1.0 - (-speed).exp())
}
