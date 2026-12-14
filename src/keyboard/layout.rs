//! The layouts themselves are data, in layouts.json, taken from xkb.

use std::sync::LazyLock;

use serde::Deserialize;

use super::accents;
use super::finger::Finger;

/// Where the space bar lives, after the four rows of keys.
pub const SPACE_ROW: usize = 4;

/// Marks a layer of a key that types nothing.
const NOTHING: char = ' ';

static LAYOUTS: LazyLock<Vec<Layout>> = LazyLock::new(|| {
    let sources: Vec<Source> =
        serde_json::from_str(include_str!("layouts.json")).expect("layouts.json is valid");
    sources.into_iter().map(Layout::from).collect()
});

/// A step toward a character: a key, with or without Shift and AltGr. Accents
/// typed with a dead key take two.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Press {
    pub row: usize,
    pub col: usize,
    pub shift: bool,
    pub alt: bool,
}

impl Press {
    const SPACE: Press = Press { row: SPACE_ROW, col: 0, shift: false, alt: false };
}

#[derive(Deserialize)]
struct Source {
    id: String,
    name: String,
    iso: bool,
    language: Option<String>,
    altgr_space: Option<char>,
    /// For each row: plain, Shift, AltGr, AltGr and Shift.
    rows: [[String; 4]; 4],
}

/// What one key types: plain, Shift, AltGr, AltGr and Shift.
type Key = [char; 4];

#[derive(PartialEq, Debug)]
pub struct Layout {
    pub id: String,
    pub name: String,
    /// The language people usually type on it.
    pub language: Option<String>,
    /// ISO keyboards have one more key, between left Shift and the letters.
    pub(super) iso: bool,
    /// What AltGr and Space type together.
    altgr_space: Option<char>,
    rows: [Vec<Key>; 4],
}

impl From<Source> for Layout {
    fn from(source: Source) -> Self {
        let rows = source.rows.map(|layers| {
            let layer = |n: usize, col| layers[n].chars().nth(col).unwrap_or(NOTHING);
            let count = layers[0].chars().count();
            (0..count).map(|col| [0, 1, 2, 3].map(|n| layer(n, col))).collect()
        });
        let Source { id, name, iso, language, altgr_space, .. } = source;
        Layout { id, name, iso, language, altgr_space, rows }
    }
}

impl Layout {
    pub fn all() -> &'static [Layout] {
        &LAYOUTS
    }

    pub fn find(id: &str) -> Option<&'static Layout> {
        LAYOUTS.iter().find(|layout| layout.id == id)
    }

    /// QWERTY, as sold in the United States.
    pub fn standard() -> &'static Layout {
        &LAYOUTS[0]
    }

    pub fn rows(&self) -> &[Vec<Key>; 4] {
        &self.rows
    }

    /// How far each row starts from the left edge, in key widths.
    pub fn offset(&self, row: usize) -> f32 {
        match row {
            0 => 0.0,
            1 => 1.5,
            2 => 1.75,
            _ if self.iso => 1.25,
            _ => 2.25,
        }
    }

    /// What a physical key types on this layout, whatever the system's.
    pub fn types(&self, (row, col): (usize, usize), shift: bool, alt: bool) -> Option<char> {
        if row == SPACE_ROW {
            return if alt { self.altgr_space } else { Some(' ') };
        }
        let key = self.rows.get(row)?.get(col)?;
        Some(key[shift as usize + 2 * alt as usize]).filter(|&ch| ch != NOTHING)
    }

    /// The keys to press for a character, in order. Empty if there's no way.
    pub fn locate(&self, ch: char) -> Vec<Press> {
        if let Some(press) = self.single(ch) {
            return vec![press];
        }
        let pair = accents::split(ch)
            .and_then(|(dead, next)| Some(vec![self.single(dead)?, self.single(next)?]));
        pair.unwrap_or_default()
    }

    fn single(&self, ch: char) -> Option<Press> {
        if ch == ' ' {
            return Some(Press::SPACE);
        }
        if self.altgr_space == Some(ch) {
            return Some(Press { alt: true, ..Press::SPACE });
        }
        // Plain keys first, so the easiest way to type a character wins.
        (0..4).find_map(|layer| {
            self.rows.iter().enumerate().find_map(|(row, keys)| {
                let col = keys.iter().position(|key| key[layer] == ch)?;
                Some(Press { row, col, shift: layer % 2 == 1, alt: layer >= 2 })
            })
        })
    }

    pub fn can_type(&self, ch: char) -> bool {
        !self.locate(ch).is_empty()
    }

    pub fn finger(&self, press: Press) -> Finger {
        let col = press.col as i32;
        match press.row {
            SPACE_ROW => Finger::Thumb,
            0 => Finger::for_column(col - 1),
            3 if self.iso => Finger::for_column(col - 1),
            _ => Finger::for_column(col),
        }
    }
}
