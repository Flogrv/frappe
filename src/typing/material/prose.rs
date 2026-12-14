//! Words of a natural language.

use std::collections::HashMap;

use super::Material;
use super::drill::Drill;
use crate::keyboard::Layout;
use crate::typing::Rng;

/// Which letters follow each pair. '^' starts a word and '$' ends one.
type Chain = HashMap<(char, char), Vec<char>>;

pub struct Prose {
    words: Vec<&'static str>,
    alphabet: Vec<char>,
    chain: Chain,
}

impl Prose {
    /// Keeps only words the keyboard can type, so French on QWERTY simply
    /// leaves the accented words out.
    pub fn new(list: &'static str, order: &str, layout: &Layout) -> Self {
        let can_type = |word: &&str| word.chars().all(|ch| layout.can_type(ch));
        let words: Vec<&str> = list.split_whitespace().filter(can_type).collect();
        let used = |ch: &char| words.iter().any(|word| word.contains(*ch));
        Prose { alphabet: order.chars().filter(used).collect(), chain: chain(&words), words }
    }

    /// A pronounceable word that doesn't exist, from the open letters.
    fn invent(&self, open: &[char], focus: Option<char>, rng: &mut Rng) -> Option<String> {
        (0..80)
            .filter_map(|_| self.babble(open, rng))
            .find(|word| focus.is_none_or(|letter| word.contains(letter)))
    }

    /// Walks the chain from letter to letter. None if it hits a dead end.
    fn babble(&self, open: &[char], rng: &mut Rng) -> Option<String> {
        let (mut a, mut b) = ('^', '^');
        let mut word = String::new();
        for length in 0.. {
            let fits = |&ch: &char| match ch {
                '$' => length >= 3,
                _ => length < 8 && open.contains(&ch),
            };
            let options: Vec<char> =
                self.chain.get(&(a, b))?.iter().copied().filter(fits).collect();
            if options.is_empty() {
                return None;
            }
            let next = *rng.pick(&options);
            if next == '$' {
                break;
            }
            word.push(next);
            (a, b) = (b, next);
        }
        Some(word)
    }

    /// Leans toward the front of the list, where the everyday words are.
    fn common_word(&self, rng: &mut Rng) -> &'static str {
        let at = (rng.unit().powf(1.6) * self.words.len() as f32) as usize;
        self.words[at.min(self.words.len() - 1)]
    }
}

fn chain(words: &[&str]) -> Chain {
    let mut chain = Chain::new();
    for word in words.iter().filter(|word| is_plain(word)) {
        let (mut a, mut b) = ('^', '^');
        for ch in word.chars().chain(['$']) {
            chain.entry((a, b)).or_default().push(ch);
            (a, b) = (b, ch);
        }
    }
    chain
}

/// Without an apostrophe or a hyphen.
fn is_plain(word: &str) -> bool {
    word.chars().all(char::is_alphabetic)
}

fn same_word(a: &str, b: &str) -> bool {
    a.trim_end_matches([',', '.']).to_lowercase() == b.to_lowercase()
}

fn capitalized(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().into_iter().flat_map(char::to_uppercase).chain(letters).collect()
}

/// Turns a list of words into something like sentences.
fn punctuate(words: &mut [String], rng: &mut Rng) {
    let count = words.len();
    let mut starts = true;
    for (i, word) in words.iter_mut().enumerate() {
        // Capitals with an accent are missing from many keyboards.
        if starts && word.starts_with(|first: char| first.is_ascii()) {
            *word = capitalized(word);
        }
        let ends = i + 1 == count || (!starts && rng.chance(14));
        if ends {
            word.push('.');
        } else if rng.chance(10) {
            word.push(',');
        }
        starts = ends;
    }
}

impl Material for Prose {
    fn alphabet(&self) -> &[char] {
        &self.alphabet
    }

    fn allows(&self, open: &[char], ch: char) -> bool {
        open.contains(&ch)
    }

    fn is_code(&self) -> bool {
        false
    }

    fn lesson(&self, open: &[char], focus: Option<char>, rng: &mut Rng) -> Vec<String> {
        let within_reach =
            |word: &&str| word.chars().count() > 1 && word.chars().all(|ch| open.contains(&ch));
        let known: Vec<&str> = self.words.iter().copied().filter(within_reach).collect();
        let focused =
            known.iter().copied().filter(|word| focus.is_some_and(|ch| word.contains(ch)));
        Drill {
            focused: focused.collect(),
            invent: &|lean, rng| self.invent(open, focus.filter(|_| lean), rng),
            known,
        }
        .lesson(focus.is_some(), rng)
    }

    fn test(&self, count: usize, punctuation: bool, rng: &mut Rng) -> Vec<String> {
        let mut words: Vec<String> = Vec::with_capacity(count);
        while words.len() < count {
            let word = self.common_word(rng);
            let recent = words.iter().rev().take(2).any(|last| same_word(last, word));
            if !recent && (punctuation || is_plain(word)) {
                words.push(word.to_string());
            }
        }
        if punctuation {
            punctuate(&mut words, rng);
        }
        words
    }
}
