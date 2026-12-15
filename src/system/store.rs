//! What frappe remembers: settings, every finished run, and how well each key
//! is known. Plain JSON under the XDG directories.

use std::collections::{BTreeMap, HashMap};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use super::summary::{self, Summary};

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Config {
    /// "omarchy" follows the desktop.
    pub theme: String,
    pub switch: String,
    /// 0 to 100.
    pub volume: u32,
    /// "auto", or the id of what to type: "fr", "rust"…
    pub words: String,
    /// "auto", or the id of a layout: "azerty", "bepo"… When it isn't the system's layout, keys
    /// type what this keyboard shows.
    pub board: String,
    /// "auto", "fr" or "en": the language of the app itself.
    pub interface: String,
    pub target_wpm: u32,
    pub punctuation: bool,
    pub keyboard: bool,
    pub guide: bool,
    pub numbers: bool,
    pub strict: bool,
    pub highlight: bool,
    pub live_stats: bool,
    pub stats_this_mode: bool,
    pub motion: bool,
    pub caret: String,
    pub text_size: u32,
    pub effects: u32,
    pub muted: bool,
    /// "lesson", "time 30", "words 25"…
    pub mode: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            theme: "omarchy".into(),
            switch: "holypanda".into(),
            volume: 60,
            words: "auto".into(),
            board: "qwerty".into(),
            interface: "auto".into(),
            target_wpm: 35,
            punctuation: false,
            keyboard: true,
            guide: false,
            numbers: false,
            strict: false,
            highlight: true,
            live_stats: true,
            stats_this_mode: false,
            motion: true,
            caret: "line".into(),
            text_size: 26,
            effects: 40,
            muted: false,
            mode: "lesson".into(),
        }
    }
}

/// How well one character is known, as running averages.
#[derive(Clone, Copy, Serialize, Deserialize, Debug, Default, PartialEq)]
pub struct KeyStat {
    pub hits: u32,
    pub misses: u32,
    /// Typical time to reach the key, in milliseconds.
    pub ms: f32,
    /// How often it is missed lately, 0 to 1.
    pub slip: f32,
}

impl KeyStat {
    pub fn hit(&mut self, ms: f32) {
        // The first few hits are a plain mean; then recent ones weigh more.
        let weight = (1.0 / (self.hits + 1) as f32).max(0.06);
        self.ms += (ms - self.ms) * weight;
        self.slip += (0.0 - self.slip) * 0.06;
        self.hits += 1;
    }

    pub fn miss(&mut self) {
        self.slip += (1.0 - self.slip) * 0.06;
        self.misses += 1;
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Progress {
    /// How many characters are open in lessons.
    pub open: usize,
    pub keys: HashMap<char, KeyStat>,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Run {
    /// Local day, as days since 1970, so streaks follow your own midnight.
    pub day: i64,
    pub at: u64,
    pub mode: String,
    pub words: String,
    pub wpm: f32,
    pub raw: f32,
    pub accuracy: f32,
    pub consistency: f32,
    pub seconds: f32,
}

pub struct Store {
    config_path: PathBuf,
    data: PathBuf,
    pub config: Config,
    /// One set of progress per thing to type.
    pub progress: BTreeMap<String, Progress>,
    pub runs: Vec<Run>,
    /// What went wrong, shown in the window.
    pub trouble: Option<String>,
}

impl Store {
    pub fn open(config_dir: &Path, data_dir: &Path) -> Self {
        let mut trouble = None;
        let config_path = config_dir.join("config.json");
        let config = read(&config_path, &mut trouble);
        let progress = read(&data_dir.join("progress.json"), &mut trouble);

        let mut runs = Vec::new();
        match fs::read_to_string(data_dir.join("runs.jsonl")) {
            // A line cut short by a crash loses one run, not the history.
            Ok(text) => {
                runs.extend(text.lines().filter_map(|line| serde_json::from_str(line).ok()))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => trouble = Some(error.to_string()),
        }
        Store { config_path, data: data_dir.into(), config, progress, runs, trouble }
    }

    pub fn save_config(&mut self) {
        let result = write(&self.config_path, &self.config);
        self.note(result);
    }

    pub fn save_progress(&mut self) {
        let result = write(&self.data.join("progress.json"), &self.progress);
        self.note(result);
    }

    pub fn add_run(&mut self, run: Run) {
        let result = (|| {
            fs::create_dir_all(&self.data)?;
            let mut line = serde_json::to_string(&run)?;
            line.push('\n');
            OpenOptions::new()
                .create(true)
                .append(true)
                .open(self.data.join("runs.jsonl"))?
                .write_all(line.as_bytes())
        })();
        self.runs.push(run);
        self.note(result);
        self.save_summary();
    }

    pub fn save_summary(&mut self) {
        let Some(last) = self.runs.last() else { return };
        if let Some(summary) = Summary::new(&self.runs, self.streak(last.day)) {
            let result = write(&self.data.join(summary::FILE), &summary);
            if result.is_err() {
                self.note(result);
            }
        }
    }

    fn note(&mut self, result: std::io::Result<()>) {
        self.trouble = result.err().map(|error| error.to_string());
    }

    /// Days in a row with at least one run, counting back from today, or from
    /// yesterday if today hasn't started yet.
    pub fn streak(&self, today: i64) -> u32 {
        let days: std::collections::HashSet<i64> = self.runs.iter().map(|run| run.day).collect();
        let mut day = if days.contains(&today) { today } else { today - 1 };
        let mut streak = 0;
        while days.contains(&day) {
            streak += 1;
            day -= 1;
        }
        streak
    }
}

fn read<T: DeserializeOwned + Default>(path: &Path, trouble: &mut Option<String>) -> T {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() != std::io::ErrorKind::NotFound {
                *trouble = Some(format!("{}: {error}", path.display()));
            }
            return T::default();
        }
    };
    serde_json::from_str(&text).unwrap_or_else(|error| {
        // Keep the damaged file: the next save would otherwise overwrite it.
        let kept = path.with_extension("json.damaged");
        let _ = fs::rename(path, &kept);
        *trouble = Some(format!("{}: {error}", kept.display()));
        T::default()
    })
}

/// Writes beside the target and renames, so a crash never leaves half a file.
fn write(path: &Path, value: &impl Serialize) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let beside = path.with_extension("json.new");
    fs::write(&beside, serde_json::to_string_pretty(value)?)?;
    fs::rename(&beside, path)
}
