//! Puts a lesson together from known words, leaning on one character.

use crate::typing::Rng;

const LESSON_CHARS: usize = 150;

pub struct Drill<'a> {
    /// Words within reach.
    pub known: Vec<&'a str>,
    /// Those of them with the character to practice.
    pub focused: Vec<&'a str>,
    /// Makes up a word, with the character to practice if asked.
    pub invent: &'a dyn Fn(bool, &mut Rng) -> Option<String>,
}

impl Drill<'_> {
    pub fn lesson(&self, leans: bool, rng: &mut Rng) -> Vec<String> {
        let mut lesson: Vec<String> = Vec::new();
        let (mut length, mut leaning) = (0, 0);
        while length < LESSON_CHARS {
            // Rare letters have few words; don't drill the same two all lesson.
            let lean = leans && leaning < 4 + self.focused.len() * 3 && rng.chance(45);
            let Some(word) = self.word(lean, rng) else { break };
            if lesson.last() == Some(&word) && rng.chance(95) {
                continue;
            }
            leaning += lean as usize;
            length += word.chars().count() + 1;
            lesson.push(word);
        }
        lesson
    }

    /// A real word when there are enough to choose from, or a made-up one.
    fn word(&self, lean: bool, rng: &mut Rng) -> Option<String> {
        let pool = if lean { &self.focused } else { &self.known };
        if rng.below(24) < pool.len() {
            return Some(rng.pick(pool).to_string());
        }
        (self.invent)(lean, rng).or_else(|| {
            let pool = if pool.is_empty() { &self.known } else { pool };
            (!pool.is_empty()).then(|| rng.pick(pool).to_string())
        })
    }
}
