//! English is the key; other languages are flat JSON files in i18n/. Follows
//! the language picked under Omarchy's Setup > Language unless one is set.

use std::collections::{BTreeSet, HashMap};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex};

static FRENCH: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("i18n/fr.json")).expect("i18n/fr.json is valid")
});
static MISSING: Mutex<BTreeSet<&str>> = Mutex::new(BTreeSet::new());
static IN_FRENCH: AtomicBool = AtomicBool::new(false);

pub fn set_language(code: &str) {
    IN_FRENCH.store(code.split(['-', '_']).next() == Some("fr"), Ordering::Relaxed);
}

pub fn in_french() -> bool {
    IN_FRENCH.load(Ordering::Relaxed)
}

pub fn tr(english: &'static str) -> &'static str {
    if in_french() {
        FRENCH.get(english).map(String::as_str).unwrap_or_else(|| {
            MISSING.lock().unwrap().insert(english);
            english
        })
    } else {
        english
    }
}

/// Fills %1 with a value.
pub fn fill(english: &'static str, value: impl ToString) -> String {
    tr(english).replace("%1", &value.to_string())
}

/// One decimal, with the language's separator.
pub fn decimal(value: f32) -> String {
    let text = format!("{value:.1}");
    if in_french() { text.replace('.', ",") } else { text }
}

pub fn duration(seconds: f32) -> String {
    let minutes = (seconds / 60.0).round() as u32;
    if seconds < 60.0 {
        format!("{seconds:.0} s")
    } else if minutes < 60 {
        format!("{minutes} min")
    } else {
        format!("{} h {:02}", minutes / 60, minutes % 60)
    }
}

/// Strings shown in French without a translation. A test walks every screen
/// and expects none.
pub fn missing() -> Vec<&'static str> {
    MISSING.lock().unwrap().iter().copied().collect()
}
