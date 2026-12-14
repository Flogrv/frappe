//! Snippets of a programming language. Whoever practices code knows the
//! letters already, so lessons open symbols and digits instead.

use std::collections::{BTreeMap, HashSet};

use super::Material;
use super::drill::Drill;
use crate::typing::Rng;

const PAIRS: [(char, char); 4] = [('(', ')'), ('[', ']'), ('{', '}'), ('<', '>')];

pub struct Code {
    snippets: Vec<&'static str>,
    /// Every piece of code between two spaces, once.
    tokens: Vec<&'static str>,
    symbols: Vec<char>,
}

impl Code {
    pub fn new(text: &'static str) -> Self {
        let mut seen = HashSet::new();
        Code {
            snippets: text.trim().split("\n\n").collect(),
            tokens: text.split_whitespace().filter(|token| seen.insert(*token)).collect(),
            symbols: symbols(text),
        }
    }

    /// Puts the symbol to practice next to a word: `(name)`, `name;`.
    fn invent(&self, open: &[char], focus: Option<char>, rng: &mut Rng) -> Option<String> {
        let is_word = |token: &&str| token.chars().all(|ch| ch.is_ascii_alphabetic());
        let words: Vec<&str> = self.tokens.iter().copied().filter(is_word).collect();
        let word = rng.pick(&words);
        let symbol = focus.unwrap_or_else(|| *rng.pick(open));
        let pair = PAIRS.iter().find(|(left, right)| [*left, *right].contains(&symbol));
        Some(match pair {
            Some((left, right)) if open.contains(left) && open.contains(right) => {
                format!("{left}{word}{right}")
            }
            _ => format!("{word}{symbol}"),
        })
    }
}

/// Symbols and digits, the most used first.
fn symbols(text: &str) -> Vec<char> {
    let mut counts: BTreeMap<char, usize> = BTreeMap::new();
    for ch in text.chars().filter(|ch| !ch.is_whitespace() && !ch.is_alphabetic()) {
        *counts.entry(ch).or_default() += 1;
    }
    let mut symbols: Vec<char> = counts.keys().copied().collect();
    symbols.sort_by_key(|ch| std::cmp::Reverse(counts[ch]));
    symbols
}

/// The words of a snippet. All but the first of each line keep no trace of
/// the line; the first carries its line break and indentation.
fn words(snippet: &str) -> Vec<String> {
    let mut words = Vec::new();
    for line in snippet.lines() {
        let indent = line.len() - line.trim_start().len();
        for (i, word) in line.split_whitespace().enumerate() {
            let start = if i == 0 { format!("\n{}", &line[..indent]) } else { String::new() };
            words.push(start + word);
        }
    }
    words
}

impl Material for Code {
    fn alphabet(&self) -> &[char] {
        &self.symbols
    }

    fn allows(&self, open: &[char], ch: char) -> bool {
        ch.is_ascii_alphabetic() || open.contains(&ch)
    }

    fn is_code(&self) -> bool {
        true
    }

    fn lesson(&self, open: &[char], focus: Option<char>, rng: &mut Rng) -> Vec<String> {
        // Bare words teach nothing here, so every token has a symbol in it.
        let useful =
            |token: &&str| token.contains(open) && token.chars().all(|ch| self.allows(open, ch));
        let known: Vec<&str> = self.tokens.iter().copied().filter(useful).collect();
        let focused =
            known.iter().copied().filter(|token| focus.is_some_and(|ch| token.contains(ch)));
        Drill {
            focused: focused.collect(),
            invent: &|lean, rng| self.invent(open, focus.filter(|_| lean), rng),
            known,
        }
        .lesson(focus.is_some(), rng)
    }

    /// Whole snippets, then whole lines until there are enough words.
    fn test(&self, count: usize, _punctuation: bool, rng: &mut Rng) -> Vec<String> {
        let mut test: Vec<String> = Vec::new();
        let mut left: Vec<&str> = Vec::new();
        loop {
            if left.is_empty() {
                left = self.snippets.clone();
            }
            for word in words(left.swap_remove(rng.below(left.len()))) {
                if test.len() >= count && word.starts_with('\n') {
                    return test;
                }
                test.push(word);
            }
        }
    }
}
