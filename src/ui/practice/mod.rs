//! The typing screen.

mod guide;
mod header;
mod letters;
mod paper;
mod status;

use eframe::egui::{Pos2, Rect, Ui, pos2, vec2};

use super::{draw, keys};
use crate::app::{App, wait};
use crate::typing::Mode;

pub use paper::wrap;
pub use status::signed;

/// How long the controls stay away after the last key.
const REST: f64 = 4.0;

/// Where moving things are, between where they were and where they belong.
#[derive(Default)]
pub struct Glide {
    caret: Option<Pos2>,
    scroll: f32,
    /// 1 with the controls showing, 0 while typing.
    chrome: Option<f32>,
    /// A new text fades in from here.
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

/// How the pieces stack. What doesn't fit is left out, the text never.
struct Stage {
    left: f32,
    width: f32,
    top: f32,
    /// The height of the row of characters, or 0.
    strip: f32,
    text_size: f32,
    line_height: f32,
    lines: f32,
    /// The width of one key, or 0 without a keyboard.
    unit: f32,
}

impl Stage {
    fn new(screen: Rect, lesson: bool, code: bool, wants_keyboard: bool) -> Self {
        let (left, width) = draw::column(screen, 980.0);
        // Code needs more lines in view, so it is set smaller.
        let tall = code && !lesson && screen.height() >= 600.0;
        let text_size = if tall || width < 620.0 { 21.0 } else { 27.0 };
        let line_height = (text_size * if tall { 1.5_f32 } else { 1.72 }).round();
        let lines = if tall { 6.0 } else { 3.0 };

        let room = screen.height() - 170.0 - line_height * lines;
        let strip = if lesson && room > 60.0 { 58.0 } else { 0.0 };
        let unit = (width / keys::COLUMNS).min(48.0);
        let fits = room - strip > unit * keys::ROWS + 60.0;
        let unit = if wants_keyboard && fits { unit } else { 0.0 };
        let mut stage = Stage { left, width, top: 0.0, strip, text_size, line_height, lines, unit };
        let spare = screen.height() - 114.0 - stage.height();
        stage.top = screen.top() + 64.0 + (spare / 2.0).max(0.0);
        stage
    }

    fn height(&self) -> f32 {
        let keyboard = if self.unit > 0.0 { self.unit * keys::ROWS + 60.0 } else { 0.0 };
        self.strip + 40.0 + self.line_height * self.lines + keyboard
    }

    fn text(&self) -> Rect {
        let min = pos2(self.left, self.top + self.strip + 40.0);
        Rect::from_min_size(min, vec2(self.width, self.line_height * self.lines))
    }

    fn keyboard(&self) -> Rect {
        let size = vec2(keys::COLUMNS, keys::ROWS) * self.unit;
        let middle = self.left + self.width / 2.0;
        Rect::from_min_size(pos2(middle - size.x / 2.0, self.text().bottom() + 30.0), size)
    }
}

impl App {
    pub fn draw_practice(&mut self, ui: &mut Ui, dt: f32) {
        let lesson = self.session.mode == Mode::Lesson;
        let (code, keyboard) = (self.material.is_code(), self.store.config.keyboard);
        let stage = Stage::new(ui.max_rect(), lesson, code, keyboard);
        let (chrome, mut busy) = self.fade_chrome(ui, dt);

        self.draw_header(ui, (stage.left, stage.width), chrome);
        if stage.strip > 0.0 {
            self.draw_letters(ui, pos2(stage.left, stage.top), stage.width);
        }
        self.draw_status(ui, pos2(stage.left, stage.top + stage.strip + 14.0), stage.width);
        busy |= self.draw_paper(ui, &stage, dt);
        if stage.unit > 0.0 {
            busy |= self.draw_keyboard(ui, stage.keyboard(), lesson);
            self.draw_pickers(ui, stage.keyboard(), chrome);
        }
        self.draw_footer(ui, chrome);

        if busy {
            ui.ctx().request_repaint();
        } else if self.session.running() && matches!(self.session.mode, Mode::Time(_)) {
            wait(ui.ctx(), 0.1);
        }
    }

    /// The controls step back while typing and return with the mouse or a
    /// pause. Returns how visible they are, and whether that is changing.
    fn fade_chrome(&mut self, ui: &Ui, dt: f32) -> (f32, bool) {
        let moved = ui.ctx().input(|i| i.pointer.velocity().length() > 20.0);
        let typing = self.session.running() && self.session.elapsed(self.now) > 0.0;
        let left = REST - self.session.idle(self.now);
        let goal = if typing && !moved && left > 0.0 { 0.0 } else { 1.0 };
        if goal == 0.0 {
            wait(ui.ctx(), left);
        }
        let chrome = self.glide.chrome.get_or_insert(goal);
        let changing = (*chrome - goal).abs() > 0.01;
        *chrome = if changing { approach(*chrome, goal, dt * 10.0) } else { goal };
        (*chrome, changing)
    }
}

/// Moves part of the way to the goal: fast at first, then slower.
fn approach(from: f32, goal: f32, speed: f32) -> f32 {
    from + (goal - from) * (1.0 - (-speed).exp())
}
