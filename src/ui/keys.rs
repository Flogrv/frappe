//! The keyboard on screen.

use eframe::egui::{Align2, Color32, Painter, Rect, Stroke, vec2};

use super::draw::{Corners, text};
use crate::keyboard::{Layout, SPACE_ROW};

/// How many keys wide and tall the whole keyboard is.
pub const COLUMNS: f32 = 15.0;
pub const ROWS: f32 = 5.0;

pub struct Cap {
    pub fill: Color32,
    pub ink: Color32,
    pub label: char,
}

/// The unlabelled keys around the characters.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ghost {
    Plain,
    LeftShift,
    RightShift,
    Space,
}

/// A character key as drawn, with its row and column.
pub type Drawn = (Rect, usize, usize);

pub struct Keyboard<'a> {
    pub layout: &'a Layout,
    pub corners: Corners,
    pub ghost: &'a dyn Fn(Ghost) -> Color32,
    /// The look of the key at a row and column, from the characters on it.
    pub cap: &'a dyn Fn(usize, usize, &[char; 4]) -> Cap,
}

impl Keyboard<'_> {
    pub fn draw(&self, painter: &Painter, rect: Rect) -> Vec<Drawn> {
        let mut keys = Vec::new();
        for row in 0..SPACE_ROW {
            self.draw_row(painter, rect, row, &mut keys);
        }
        self.draw_ghost(painter, place(rect, 4.0, SPACE_ROW, 6.5), Ghost::Space);
        keys
    }

    fn draw_row(&self, painter: &Painter, rect: Rect, row: usize, keys: &mut Vec<Drawn>) {
        let start = self.layout.offset(row);
        let end = start + self.layout.rows()[row].len() as f32;
        let (left, right) = match row {
            3 => (Ghost::LeftShift, Ghost::RightShift),
            _ => (Ghost::Plain, Ghost::Plain),
        };
        if start > 0.0 {
            self.draw_ghost(painter, place(rect, 0.0, row, start), left);
        }
        if end < COLUMNS {
            self.draw_ghost(painter, place(rect, end, row, COLUMNS - end), right);
        }
        for (col, characters) in self.layout.rows()[row].iter().enumerate() {
            let key = place(rect, start + col as f32, row, 1.0);
            let cap = (self.cap)(row, col, characters);
            self.draw_cap(painter, key, &cap);
            if row == 2 && (col == 3 || col == 6) {
                draw_bump(painter, key, cap.ink);
            }
            keys.push((key, row, col));
        }
    }

    fn draw_ghost(&self, painter: &Painter, key: Rect, ghost: Ghost) {
        painter.rect_filled(key, self.corners.small(), (self.ghost)(ghost));
    }

    fn draw_cap(&self, painter: &Painter, key: Rect, cap: &Cap) {
        painter.rect_filled(key, self.corners.small(), cap.fill);
        text(painter, key.center(), Align2::CENTER_CENTER, cap.label, key.height() * 0.4, cap.ink);
    }
}

/// The rectangle of a key, `x` and `width` in key widths.
fn place(rect: Rect, x: f32, row: usize, width: f32) -> Rect {
    let unit = rect.width() / COLUMNS;
    let gap = (unit * 0.1).max(2.0);
    let min = rect.min + vec2(x * unit, row as f32 * unit);
    Rect::from_min_size(min, vec2(width * unit - gap, unit - gap))
}

/// The bumps that bring the index fingers home.
fn draw_bump(painter: &Painter, key: Rect, ink: Color32) {
    let half = key.width() * 0.1;
    let y = key.bottom() - key.height() * 0.15;
    let stroke = Stroke::new(1.5, ink.gamma_multiply(0.7));
    painter.hline((key.center().x - half)..=(key.center().x + half), y, stroke);
}
