//! The time and the local day.

use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn unix_time() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The local day, as days since 1970. `zone` is in seconds east of UTC.
pub fn today(zone: i64) -> i64 {
    (unix_time() as i64 + zone).div_euclid(86_400)
}

/// Seconds east of UTC. The standard library can't say, so ask `date` once.
pub fn zone() -> i64 {
    let output = Command::new("date").arg("+%z").output().ok();
    let text = output.and_then(|o| String::from_utf8(o.stdout).ok()).unwrap_or_default();
    let number: i64 = text.trim().parse().unwrap_or(0);
    (number / 100 * 60 + number % 100) * 60
}
