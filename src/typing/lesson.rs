//! How lessons move forward, after keybr: start with a few characters, add one
//! whenever every character so far is typed at the target speed, and lean on
//! the weakest.

use std::collections::HashMap;

use crate::system::store::KeyStat;

/// How many characters a new typist starts with.
pub const START: usize = 6;
/// A character needs this many clean hits before its speed means anything.
pub const MIN_HITS: u32 = 12;

type Stats = HashMap<char, KeyStat>;

/// 1.0 is the target speed. Mistakes count against a character too.
pub fn confidence(stat: Option<&KeyStat>, target_wpm: u32) -> f32 {
    let Some(stat) = stat.filter(|stat| stat.hits > 0) else { return 0.0 };
    let target_ms = 12_000.0 / target_wpm as f32;
    (target_ms / stat.ms.max(1.0)) * (1.0 - stat.slip).powi(2)
}

pub fn mastered(stat: Option<&KeyStat>, target_wpm: u32) -> bool {
    stat.is_some_and(|stat| stat.hits >= MIN_HITS) && confidence(stat, target_wpm) >= 1.0
}

/// How many characters are open. Never fewer than before: a bad day doesn't
/// take any away.
pub fn unlocked(alphabet: &[char], stats: &Stats, before: usize, target_wpm: u32) -> usize {
    let mut open = before.clamp(START.min(alphabet.len()), alphabet.len());
    while open < alphabet.len()
        && alphabet[..open].iter().all(|ch| mastered(stats.get(ch), target_wpm))
    {
        open += 1;
    }
    open
}

/// The character a lesson leans on: the newest until it has been tried, then
/// the weakest.
pub fn focus(open: &[char], stats: &Stats, target_wpm: u32) -> Option<char> {
    let untried = |ch: &&char| stats.get(ch).is_none_or(|stat| stat.hits < MIN_HITS);
    if open.len() > START
        && let Some(new) = open.iter().rev().find(untried)
    {
        return Some(*new);
    }
    let score = |ch: &char| confidence(stats.get(ch), target_wpm);
    open.iter().copied().min_by(|a, b| score(a).total_cmp(&score(b)))
}
