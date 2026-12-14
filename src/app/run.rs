//! The life of a run: a new text, its end, and what is remembered of it.

use std::time::{SystemTime, UNIX_EPOCH};

use super::{App, Screen};
use crate::system::store::Run;
use crate::typing::{Mode, Outcome, Sample, Session, lesson};

pub struct Finished {
    pub outcome: Outcome,
    /// Against the average of the last ten runs of the same kind.
    pub change: Option<f32>,
    pub best: bool,
    pub recorded: bool,
    /// Characters this run opened up.
    pub opened: Vec<char>,
    /// When it ended.
    pub at: f64,
}

impl App {
    /// A fresh text in the current mode.
    pub fn restart(&mut self) {
        let target = self.target();
        let alphabet = self.material.alphabet();
        let progress = self.store.progress.entry(self.subject.id.into()).or_default();
        self.open = lesson::unlocked(alphabet, &progress.keys, progress.open, target);
        self.focus = lesson::focus(&alphabet[..self.open], &progress.keys, target);

        let mode = Mode::parse(&self.store.config.mode);
        let words = self.next_words(mode);
        self.session = Session::new(mode, &words);
        self.glide.reset(self.now);
        self.input.dead = None;
        self.screen = Screen::Practice;
    }

    fn next_words(&mut self, mode: Mode) -> Vec<String> {
        let punctuation = self.store.config.punctuation;
        let open = &self.material.alphabet()[..self.open];
        match mode {
            Mode::Lesson => self.material.lesson(open, self.focus, &mut self.rng),
            Mode::Time(_) => self.material.test(60, punctuation, &mut self.rng),
            Mode::Words(n) => self.material.test(n as usize, punctuation, &mut self.rng),
        }
    }

    /// Keeps a timed test well ahead of the typist.
    pub(super) fn top_up(&mut self) {
        let ahead = self.session.cells.len() - self.session.pos;
        if matches!(self.session.mode, Mode::Time(_)) && ahead < 250 {
            let more = self.material.test(40, self.store.config.punctuation, &mut self.rng);
            self.session.extend(&more);
        }
    }

    pub(super) fn finish(&mut self) {
        let outcome = self.session.outcome(self.now);
        let opened = self.learn();
        // Leaning on the space bar isn't a run worth remembering.
        let recorded = outcome.right >= 10 && outcome.accuracy >= 50.0;
        let before = self.speeds_so_far();
        let recent = &before[before.len().saturating_sub(10)..];
        let average = recent.iter().sum::<f32>() / recent.len().max(1) as f32;
        self.finished = Some(Finished {
            change: (!recent.is_empty()).then_some(outcome.wpm - average),
            best: recorded && !before.is_empty() && before.iter().all(|&wpm| wpm < outcome.wpm),
            recorded,
            opened,
            at: self.now,
            outcome: outcome.clone(),
        });
        if recorded {
            self.record(&outcome);
        }
        if self.session.mode == Mode::Lesson {
            // Lessons flow into each other; the result sits above the next one.
            self.restart();
        } else {
            self.screen = Screen::Result;
        }
    }

    /// Takes in how each character went. Returns the ones this opened up.
    fn learn(&mut self) -> Vec<char> {
        let target = self.target();
        let alphabet = self.material.alphabet();
        let progress = self.store.progress.entry(self.subject.id.into()).or_default();
        for sample in &self.session.samples {
            let (Sample::Hit { ch, .. } | Sample::Miss { ch }) = *sample;
            if !self.material.allows(alphabet, ch) {
                continue;
            }
            let stat = progress.keys.entry(ch).or_default();
            match *sample {
                Sample::Hit { ms, .. } => stat.hit(ms),
                Sample::Miss { .. } => stat.miss(),
            }
        }
        let open = lesson::unlocked(alphabet, &progress.keys, self.open, target);
        progress.open = open;
        self.store.save_progress();
        alphabet[self.open.min(open)..open].to_vec()
    }

    /// The speed of every earlier run of the same kind.
    fn speeds_so_far(&self) -> Vec<f32> {
        let mode = &self.store.config.mode;
        let same = |run: &&Run| run.mode == *mode && run.words == self.subject.id;
        self.store.runs.iter().filter(same).map(|run| run.wpm).collect()
    }

    fn record(&mut self, outcome: &Outcome) {
        self.store.add_run(Run {
            day: self.today(),
            at: unix_time(),
            mode: self.store.config.mode.clone(),
            words: self.subject.id.into(),
            wpm: outcome.wpm,
            raw: outcome.raw,
            accuracy: outcome.accuracy,
            consistency: outcome.consistency,
            seconds: outcome.seconds,
        });
    }

    pub fn today(&self) -> i64 {
        today(self.zone)
    }
}

/// The local day, as days since 1970.
pub(super) fn today(zone: i64) -> i64 {
    (unix_time() as i64 + zone).div_euclid(86_400)
}

fn unix_time() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Seconds east of UTC. The standard library can't say, so ask `date` once.
pub(super) fn zone() -> i64 {
    let output = std::process::Command::new("date").arg("+%z").output().ok();
    let text = output.and_then(|o| String::from_utf8(o.stdout).ok()).unwrap_or_default();
    let number: i64 = text.trim().parse().unwrap_or(0);
    (number / 100 * 60 + number % 100) * 60
}
