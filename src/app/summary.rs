//! One line on how it's going, for `frappe --summary` and the bar widget.

use super::run::{today, zone};
use crate::system::store::Store;

/// Speed over the last ten runs and the streak. Empty before the first run.
pub fn summary(store: &Store) -> String {
    let recent = &store.runs[store.runs.len().saturating_sub(10)..];
    if recent.is_empty() {
        return String::new();
    }
    let average = recent.iter().map(|run| run.wpm).sum::<f32>() / recent.len() as f32;
    match store.streak(today(zone())) {
        0 => format!("{average:.0} wpm"),
        1 => format!("{average:.0} wpm · 1 day in a row"),
        days => format!("{average:.0} wpm · {days} days in a row"),
    }
}
