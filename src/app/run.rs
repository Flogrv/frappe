//! The life of a run: a new text, its end, and what is remembered of it.

use super::{App, Screen};
use crate::system::clock::{self, unix_time};
use crate::system::store::Run;
use crate::typing::{Mode, Outcome, Rng, Sample, Session, lesson};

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
        self.practice_day = self.today();
        let words = self.next_words(mode);
        self.session = Session::new(mode, &words);
        self.reset_input();
    }

    pub fn retry(&mut self) {
        if self.session.mode == Mode::Daily && self.practice_day != self.today() {
            self.restart();
            return;
        }
        self.session.retry();
        self.finished = None;
        self.reset_input();
    }

    fn reset_input(&mut self) {
        self.session.strict = self.store.config.strict;
        self.glide.reset(self.now);
        self.input.dead = None;
        self.screen = Screen::Practice;
    }

    fn next_words(&mut self, mode: Mode) -> Vec<String> {
        let open = &self.material.alphabet()[..self.open];
        match mode {
            Mode::Lesson => self.material.lesson(open, self.focus, &mut self.rng),
            Mode::Time(_) => self.test_words(60),
            Mode::Words(n) => self.test_words(n as usize),
            Mode::Survival => self.test_words(30),
            Mode::Daily => {
                self.material.test(40, false, &mut Rng::new((self.practice_day as u64) << 1))
            }
        }
    }

    fn test_words(&mut self, count: usize) -> Vec<String> {
        let config = &self.store.config;
        let mut words = self.material.test(count, config.punctuation, &mut self.rng);
        if config.numbers && !self.material.is_code() {
            for group in words.chunks_mut(6) {
                let at = self.rng.below(group.len());
                let suffix = group[at].trim_start_matches(|c: char| !matches!(c, '.' | ','));
                group[at] = format!("{}{suffix}", self.rng.below(1000));
            }
        }
        words
    }

    pub fn toggle_mute(&mut self) {
        self.store.config.muted ^= true;
        self.store.save_config();
        if self.store.config.muted {
            self.pending.clear();
        }
    }

    /// Keeps a timed test well ahead of the typist.
    pub(super) fn top_up(&mut self) {
        let ahead = self.session.cells.len() - self.session.pos;
        if matches!(self.session.mode, Mode::Time(_)) && ahead < 250 {
            let more = self.test_words(40);
            self.session.extend(&more);
        }
    }

    pub(super) fn finish(&mut self) {
        let outcome = self.session.outcome(self.now);
        let opened = self.learn();
        // Leaning on the space bar isn't a run worth remembering.
        let recorded = !self.session.lost() && outcome.right >= 10 && outcome.accuracy >= 50.0;
        let before = self.speeds_so_far();
        self.end_sound(recorded, !opened.is_empty());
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
        let mode = self.run_mode();
        let same = |run: &&Run| {
            run.mode == mode
                && run.words == self.subject.id
                && (self.session.mode != Mode::Daily || run.day == self.practice_day)
        };
        self.store.runs.iter().filter(same).map(|run| run.wpm).collect()
    }

    /// The daily text depends on which words the chosen layout can type.
    pub fn run_mode(&self) -> String {
        if self.session.mode == Mode::Daily {
            format!("daily {}", self.layout.id)
        } else {
            self.store.config.mode.clone()
        }
    }

    fn record(&mut self, outcome: &Outcome) {
        self.store.add_run(Run {
            day: if self.session.mode == Mode::Daily { self.practice_day } else { self.today() },
            at: unix_time(),
            mode: self.run_mode(),
            words: self.subject.id.into(),
            wpm: outcome.wpm,
            raw: outcome.raw,
            accuracy: outcome.accuracy,
            consistency: outcome.consistency,
            seconds: outcome.seconds,
        });
    }

    pub fn today(&self) -> i64 {
        clock::today(self.zone)
    }
}
