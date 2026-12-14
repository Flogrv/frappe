//! Dead keys. Layouts spell them as combining characters, so the dead ^ of a
//! French keyboard is never mistaken for a plain one.

struct Accent {
    dead: char,
    /// What the key types on its own, followed by a space.
    alone: char,
    accented: &'static str,
    plain: &'static str,
}

const ACCENTS: [Accent; 6] = [
    Accent { dead: '\u{300}', alone: '`', accented: "àèìòù", plain: "aeiou" },
    Accent { dead: '\u{301}', alone: '´', accented: "áéíóúý", plain: "aeiouy" },
    Accent { dead: '\u{302}', alone: '^', accented: "âêîôû", plain: "aeiou" },
    Accent { dead: '\u{303}', alone: '~', accented: "ãñõ", plain: "ano" },
    Accent { dead: '\u{308}', alone: '¨', accented: "äëïöüÿ", plain: "aeiouy" },
    Accent { dead: '\u{327}', alone: '¸', accented: "ç", plain: "c" },
];

pub fn is_dead(ch: char) -> bool {
    ACCENTS.iter().any(|accent| accent.dead == ch)
}

/// The character to print on a key: a dead key shows its accent.
pub fn printed(ch: char) -> char {
    ACCENTS.iter().find(|accent| accent.dead == ch).map_or(ch, |accent| accent.alone)
}

/// A dead key followed by another key, as in ^ then e for ê.
pub fn compose(dead: char, next: char) -> Option<char> {
    let accent = ACCENTS.iter().find(|accent| accent.dead == dead)?;
    if next == ' ' {
        return Some(accent.alone);
    }
    let at = accent.plain.chars().position(|plain| plain == lower(next))?;
    let accented = accent.accented.chars().nth(at)?;
    Some(if next.is_uppercase() { upper(accented) } else { accented })
}

/// The dead key and the key after it that make up a character.
pub fn split(ch: char) -> Option<(char, char)> {
    ACCENTS.iter().find_map(|accent| {
        if accent.alone == ch {
            return Some((accent.dead, ' '));
        }
        let at = accent.accented.chars().position(|accented| accented == lower(ch))?;
        let plain = accent.plain.chars().nth(at)?;
        Some((accent.dead, if ch.is_uppercase() { upper(plain) } else { plain }))
    })
}

fn lower(ch: char) -> char {
    ch.to_lowercase().next().unwrap_or(ch)
}

fn upper(ch: char) -> char {
    ch.to_uppercase().next().unwrap_or(ch)
}
