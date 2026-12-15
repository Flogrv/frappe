//! The text to type, with its caret.

use std::ops::Range;

use eframe::egui::{Color32, Painter, Pos2, Rect, Stroke, Ui, Vec2, pos2, vec2};

use super::{Stage, approach};
use crate::app::App;
use crate::typing::{Cell, Mark};
use crate::ui::draw;
use crate::ui::theme::mix;

/// How long a typed letter takes to change color, and a new text to appear.
const INK: f32 = 0.12;
const ENTRY: f32 = 0.22;
const SLIP: f32 = 0.35;

/// Splits the text into lines of at most `columns`, never inside a word. The
/// space or line break that ends a line stays on it.
pub fn wrap(cells: &[Cell], columns: usize) -> Vec<Range<usize>> {
    let mut lines = Vec::new();
    let (mut start, mut word) = (0, 0);
    for (i, cell) in cells.iter().enumerate() {
        if i - start >= columns && word > start && !cell.separates() {
            lines.push(start..word);
            start = word;
        }
        if cell.separates() {
            word = i + 1;
        }
        if cell.ch == '\n' {
            lines.push(start..word);
            start = word;
        }
    }
    if start < cells.len() {
        lines.push(start..cells.len());
    }
    lines
}

/// Where letters go.
struct Grid {
    area: Rect,
    size: f32,
    advance: f32,
    line_height: f32,
    scroll: f32,
    /// How far a new text has faded in, 0 to 1.
    entry: f32,
}

impl Grid {
    fn new(stage: &Stage, dots: f32) -> Self {
        // JetBrains Mono is 0.6 em wide; whole pixels keep the letters even.
        let advance = (stage.text_size * 0.6 * dots).round() / dots;
        let (size, line_height) = (stage.text_size, stage.line_height);
        Grid { area: stage.text(), size, advance, line_height, scroll: 0.0, entry: 1.0 }
    }

    fn columns(&self) -> usize {
        ((self.area.width() / self.advance) as usize).max(12)
    }

    /// The top left corner of a letter.
    fn at(&self, line: f32, col: f32) -> Pos2 {
        self.area.min + vec2(col * self.advance, (line - self.scroll) * self.line_height)
    }

    /// Lines fade at the top and the bottom edge.
    fn fade(&self, line: usize, shown: f32) -> f32 {
        let offset = line as f32 - self.scroll;
        (offset + 1.0).min(shown - offset).clamp(0.0, 1.0) * self.entry
    }
}

impl App {
    /// Returns whether something is still moving.
    pub(super) fn draw_paper(&mut self, ui: &Ui, stage: &Stage, dt: f32) -> bool {
        let mut grid = Grid::new(stage, ui.ctx().pixels_per_point());
        let painter = ui.painter().with_clip_rect(grid.area.expand2(vec2(6.0, 0.0)));
        let lines = wrap(&self.session.cells, grid.columns());
        let pos = self.session.pos;
        let last = lines.len().saturating_sub(1);
        let line = lines.iter().position(|line| line.contains(&pos)).unwrap_or(last);
        let column = pos - lines.get(line).map_or(0, |line| line.start);

        // Keep one finished line in view above the current one.
        let goal = (line as f32 - 1.0).min(lines.len() as f32 - stage.lines).max(0.0);
        let mut busy = self.scroll_to(goal, dt);
        grid.scroll = self.glide.scroll;
        if self.store.config.motion {
            grid.entry = (((self.now - self.glide.since) as f32) / ENTRY).clamp(0.0, 1.0);
        }
        busy |= grid.entry < 1.0;

        for (n, range) in lines.into_iter().enumerate() {
            let fade = grid.fade(n, stage.lines);
            if fade > 0.0 {
                busy |= self.draw_line(&painter, &grid, n, range, fade);
            }
        }
        busy | self.draw_caret(&painter, &grid, vec2(column as f32, line as f32), dt)
    }

    fn scroll_to(&mut self, goal: f32, dt: f32) -> bool {
        let scroll = &mut self.glide.scroll;
        let moving = (*scroll - goal).abs() > 0.004;
        *scroll = if moving { approach(*scroll, goal, dt * 14.0) } else { goal };
        moving
    }

    fn draw_line(
        &self,
        painter: &Painter,
        grid: &Grid,
        line: usize,
        range: Range<usize>,
        fade: f32,
    ) -> bool {
        let mut busy = false;
        if self.store.config.highlight && range.contains(&self.session.pos) {
            self.highlight(painter, grid, line, &range);
        }
        for (col, i) in range.enumerate() {
            let cell = &self.session.cells[i];
            let t = if self.store.config.motion {
                ((self.now - cell.at) as f32 / INK).clamp(0.0, 1.0)
            } else {
                1.0
            };
            busy |= t < 1.0;
            let at = grid.at(line as f32, col as f32);
            if let Some(shown) = self.shown(i) {
                let ink = self.ink(cell.mark, t).gamma_multiply(fade);
                draw_letter(painter, grid, at, shown, ink);
            }
            // Mistakes are underlined too, so color isn't the only sign.
            if matches!(cell.mark, Mark::Wrong | Mark::Missed) {
                let y = at.y + grid.line_height * 0.5 + grid.size * 0.62;
                let stroke = Stroke::new(2.0, self.colors.error.gamma_multiply(fade * t));
                painter.hline((at.x + 1.0)..=(at.x + grid.advance - 1.0), y, stroke);
            }
        }
        busy
    }

    fn highlight(&self, p: &Painter, grid: &Grid, line: usize, range: &Range<usize>) {
        let s = &self.session;
        let mut start = s.pos;
        let mut end = s.pos + 1;
        if !s.cells[s.pos].ch.is_whitespace() {
            while start > range.start && !s.cells[start - 1].ch.is_whitespace() {
                start -= 1;
            }
            while end < range.end && !s.cells[end].ch.is_whitespace() {
                end += 1;
            }
        }
        let at = grid.at(line as f32, (start - range.start) as f32);
        let width = (end - start) as f32 * grid.advance;
        let rect = Rect::from_min_size(at, vec2(width, grid.line_height));
        let rect = rect.shrink2(vec2(-3.0, grid.size * 0.16));
        p.rect_filled(rect, 6.0, self.colors.accent.gamma_multiply(0.09 * grid.entry));
    }

    /// What to draw for a cell. A line break shows once it's time to press Enter.
    fn shown(&self, i: usize) -> Option<char> {
        match self.session.cells[i].ch {
            ' ' => (i == self.session.pos).then_some('·'),
            '\n' => (i == self.session.pos).then_some('↓'),
            ch => Some(ch),
        }
    }

    fn ink(&self, mark: Mark, t: f32) -> Color32 {
        let colors = &self.colors;
        match mark {
            Mark::Right => mix(colors.sub, colors.fg, t),
            Mark::Wrong => mix(colors.sub, colors.error, t),
            Mark::Pending | Mark::Missed | Mark::Given => colors.sub,
        }
    }

    /// `target` is the column and line the caret belongs at.
    fn draw_caret(&mut self, painter: &Painter, grid: &Grid, target: Vec2, dt: f32) -> bool {
        let target = target.to_pos2();
        let caret = self.glide.caret.get_or_insert(target);
        // A new line is a jump to the left edge, not a slide across the text.
        let moving = caret.y == target.y && (caret.x - target.x).abs() > 0.02;
        *caret =
            if moving { pos2(approach(caret.x, target.x, dt * 30.0), target.y) } else { target };

        let slipped = (self.now - self.session.last_wrong) as f32;
        let ink = mix(self.colors.error, self.colors.accent, slipped / SLIP);
        let height = grid.size * 1.22;
        let corner = grid.at(caret.y, caret.x) + vec2(-1.5, (grid.line_height - height) / 2.0);
        let (bar, opacity) = match self.store.config.caret.as_str() {
            "underline" => (
                Rect::from_min_size(corner + vec2(1.0, height - 2.0), vec2(grid.advance, 3.0)),
                1.0,
            ),
            "block" => {
                (Rect::from_min_size(corner + vec2(1.0, 0.0), vec2(grid.advance, height)), 0.4)
            }
            _ => (Rect::from_min_size(corner, vec2(2.5, height)), 1.0),
        };
        painter.rect_filled(bar, 1.25, ink.gamma_multiply(grid.entry * opacity));
        moving || slipped < SLIP
    }
}

fn draw_letter(painter: &Painter, grid: &Grid, at: Pos2, ch: char, ink: Color32) {
    let font = draw::font(grid.size);
    let galley = painter.layout_no_wrap(ch.to_string(), font, Color32::PLACEHOLDER);
    let top = at.y + (grid.line_height - galley.size().y) / 2.0;
    painter.galley(pos2(at.x, top), galley, ink);
}
