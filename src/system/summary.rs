//! One line on how it's going, for `frappe --summary` and the bar widget. It
//! has a small file of its own, so it costs the same after years of practice.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::store::Run;

/// Where it is kept, next to the history.
pub const FILE: &str = "summary.json";
/// Far more than the file ever needs.
const MOST_BYTES: u64 = 4096;

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Summary {
    /// Speed over the last ten runs.
    average: f32,
    /// Days in a row up to the last run, and the day of that run.
    streak: u32,
    day: i64,
}

impl Summary {
    /// None before the first run.
    pub fn new(runs: &[Run], streak: u32) -> Option<Self> {
        let recent = &runs[runs.len().saturating_sub(10)..];
        let average = recent.iter().map(|run| run.wpm).sum::<f32>() / recent.len() as f32;
        Some(Summary { average, streak, day: runs.last()?.day })
    }

    pub fn load(data_dir: &Path) -> Option<Self> {
        let mut text = String::new();
        let file = File::open(data_dir.join(FILE)).ok()?;
        file.take(MOST_BYTES).read_to_string(&mut text).ok()?;
        serde_json::from_str(&text).ok()
    }

    pub fn describe(&self, today: i64) -> String {
        // A streak lasts until a whole day goes by without a run.
        let streak = if today - self.day <= 1 { self.streak } else { 0 };
        let average = self.average;
        match streak {
            0 => format!("{average:.0} wpm"),
            1 => format!("{average:.0} wpm · 1 day in a row"),
            days => format!("{average:.0} wpm · {days} days in a row"),
        }
    }
}
