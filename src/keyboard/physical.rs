//! Physical keys, which egui names after their label on a US keyboard.

use eframe::egui::Key::{self, *};

use super::layout::{Layout, SPACE_ROW};

const ROWS: [&[Key]; 3] = [
    &[Backtick, Num1, Num2, Num3, Num4, Num5, Num6, Num7, Num8, Num9, Num0, Minus, Equals],
    &[Q, W, E, R, T, Y, U, I, O, P, OpenBracket, CloseBracket],
    &[A, S, D, F, G, H, J, K, L, Semicolon, Quote],
];
const BOTTOM: [Key; 10] = [Z, X, C, V, B, N, M, Comma, Period, Slash];

impl Layout {
    /// The row and column a physical key occupies.
    pub fn spot(&self, key: Key) -> Option<(usize, usize)> {
        match key {
            Space => return Some((SPACE_ROW, 0)),
            Backslash => return Some(if self.iso { (2, 11) } else { (1, 12) }),
            IntlBackslash if self.iso => return Some((3, 0)),
            _ => {}
        }
        for (row, keys) in ROWS.iter().enumerate() {
            if let Some(col) = keys.iter().position(|&k| k == key) {
                return Some((row, col));
            }
        }
        BOTTOM.iter().position(|&k| k == key).map(|col| (3, col + self.iso as usize))
    }
}
