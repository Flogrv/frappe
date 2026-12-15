//! One run of typing: what was asked and what was typed.
//!
//! Time is passed in as seconds, so tests drive a session without waiting.

use super::outcome::{Outcome, Stroke};

/// A pause longer than this in a lesson stops the clock instead of hurting the score.
const PAUSE: f64 = 3.0;
/// Gaps longer than this say nothing about how well a key is known.
const MAX_KEY_GAP: f64 = 2.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Lesson,
    Time(u32),
    Words(u32),
    Daily,
    Survival,
}

impl Mode {
    /// Reads "lesson", "time 30" or "words 25". Anything else is a lesson.
    pub fn parse(text: &str) -> Self {
        let (kind, count) = text.split_once(' ').unwrap_or((text, ""));
        let count = count.parse().ok().filter(|n| (1..=1000).contains(n));
        match (kind, count) {
            ("daily", _) if text == kind => Mode::Daily,
            ("survival", _) if text == kind => Mode::Survival,
            ("time", Some(n)) => Mode::Time(n),
            ("words", Some(n)) => Mode::Words(n),
            _ => Mode::Lesson,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    Pending,
    Right,
    Wrong,
    /// Skipped by pressing space in the middle of a word.
    Missed,
    /// Indentation, which is never typed, like in an editor.
    Given,
}

#[derive(Clone, Debug)]
pub struct Cell {
    pub ch: char,
    pub mark: Mark,
    /// Once a letter has been missed, retyping it is no longer a fair sample.
    tainted: bool,
    /// When it was last touched, so the view can fade its color in.
    pub at: f64,
}

impl Cell {
    fn new(ch: char, mark: Mark) -> Self {
        Cell { ch, mark, tainted: false, at: f64::MIN }
    }

    /// A space or a line break between two words.
    pub fn separates(&self) -> bool {
        self.ch.is_whitespace() && self.mark != Mark::Given
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sample {
    Hit { ch: char, ms: f32 },
    Miss { ch: char },
}

pub struct Session {
    pub mode: Mode,
    pub cells: Vec<Cell>,
    pub pos: usize,
    pub samples: Vec<Sample>,
    pub last_wrong: f64,
    pub strict: bool,
    pub combo: u32,
    pub peak_combo: u32,
    mistakes: u32,
    started: Option<f64>,
    last: f64,
    last_was_right: bool,
    paused: f64,
    ended: Option<f64>,
    strokes: Vec<Stroke>,
}

impl Session {
    pub fn new(mode: Mode, words: &[String]) -> Self {
        let mut session = Session {
            mode,
            cells: Vec::new(),
            pos: 0,
            samples: Vec::new(),
            last_wrong: f64::MIN,
            strict: false,
            combo: 0,
            peak_combo: 0,
            mistakes: 0,
            started: None,
            last: 0.0,
            last_was_right: false,
            paused: 0.0,
            ended: None,
            strokes: Vec::new(),
        };
        session.extend(words);
        session
    }

    /// Timed tests never run out of text: more words are added as they go.
    pub fn extend(&mut self, words: &[String]) {
        for word in words {
            let text = word.trim_start();
            let gap = if text.len() < word.len() { &word[..word.len() - text.len()] } else { " " };
            if !self.cells.is_empty() {
                self.push_gap(gap);
            }
            self.cells.extend(text.chars().map(|ch| Cell::new(ch, Mark::Pending)));
        }
    }

    /// A space, or a line break and the indentation after it.
    fn push_gap(&mut self, gap: &str) {
        for (i, ch) in gap.chars().enumerate() {
            self.cells.push(Cell::new(ch, if i == 0 { Mark::Pending } else { Mark::Given }));
        }
    }

    pub fn retry(&mut self) {
        let mut cells = std::mem::take(&mut self.cells);
        for cell in &mut cells {
            if cell.mark != Mark::Given {
                *cell = Cell::new(cell.ch, Mark::Pending);
            }
        }
        *self = Self { cells, strict: self.strict, ..Self::new(self.mode, &[]) };
    }

    pub fn lives(&self) -> u32 {
        3u32.saturating_sub(self.mistakes)
    }

    pub fn lost(&self) -> bool {
        self.mode == Mode::Survival && self.lives() == 0
    }

    pub fn accuracy(&self) -> f32 {
        100.0 - 100.0 * self.mistakes as f32 / self.strokes.len().max(1) as f32
    }

    pub fn running(&self) -> bool {
        self.started.is_some() && self.ended.is_none()
    }

    /// Seconds since the last key.
    pub fn idle(&self, now: f64) -> f64 {
        now - self.last
    }

    pub fn finished(&self) -> bool {
        self.ended.is_some()
    }

    pub fn expected(&self) -> Option<char> {
        self.cells.get(self.pos).map(|cell| cell.ch)
    }

    pub fn elapsed(&self, now: f64) -> f64 {
        let Some(start) = self.started else { return 0.0 };
        let end = self.ended.unwrap_or(now);
        let idle = match self.mode {
            // A lesson waits for you: only count up to the pause threshold.
            Mode::Lesson if self.ended.is_none() => (end - self.last - PAUSE).max(0.0),
            _ => 0.0,
        };
        (end - start - self.paused - idle).max(0.0)
    }

    pub fn remaining(&self, now: f64) -> Option<f64> {
        match self.mode {
            Mode::Time(limit) => Some((limit as f64 - self.elapsed(now)).max(0.0)),
            _ => None,
        }
    }

    /// Ends a timed test when its time is up.
    pub fn tick(&mut self, now: f64) {
        if let (Mode::Time(limit), Some(start), None) = (self.mode, self.started, self.ended)
            && now - start >= limit as f64
        {
            self.ended = Some(start + limit as f64);
        }
    }

    pub fn type_char(&mut self, ch: char, now: f64) {
        self.tick(now);
        let Some(expected) = self.expected().filter(|_| !self.finished()) else { return };
        let ch = if ch == '’' { '\'' } else { ch };
        // A stray space before the first word isn't a start.
        if ch == ' '
            && expected != ' '
            && (self.pos == 0 || self.cells[self.pos - 1].ch.is_whitespace())
        {
            return;
        }
        let gap = self.gap_since_last_key(now);
        let right = ch == expected;
        self.strokes.push(Stroke { at: self.elapsed(now) as f32, right });
        if right {
            self.accept(ch, gap, now);
        } else {
            self.refuse(ch, now);
        }
        self.last_was_right = right;
        if self.pos >= self.cells.len() || self.lost() {
            self.ended = Some(now);
        }
    }

    /// Starts the clock on the first key, and leaves long pauses out of lessons.
    fn gap_since_last_key(&mut self, now: f64) -> f64 {
        if self.started.is_none() {
            self.started = Some(now);
            self.last = now;
        }
        let gap = now - self.last;
        if self.mode == Mode::Lesson && gap > PAUSE {
            self.paused += gap - PAUSE;
        }
        self.last = now;
        gap
    }

    fn accept(&mut self, ch: char, gap: f64, now: f64) {
        let cell = &self.cells[self.pos];
        self.combo += 1;
        self.peak_combo = self.peak_combo.max(self.combo);
        if !cell.tainted && self.last_was_right && gap <= MAX_KEY_GAP {
            self.samples.push(Sample::Hit { ch, ms: (gap * 1000.0) as f32 });
        }
        self.leave(Mark::Right, now);
        while self.cells.get(self.pos).is_some_and(|cell| cell.mark == Mark::Given) {
            self.pos += 1;
        }
    }

    fn refuse(&mut self, ch: char, now: f64) {
        self.last_wrong = now;
        self.combo = 0;
        self.mistakes += 1;
        let cell = &mut self.cells[self.pos];
        if !cell.tainted {
            self.samples.push(Sample::Miss { ch: cell.ch });
        }
        cell.tainted = true;
        if self.strict || matches!(self.mode, Mode::Survival | Mode::Daily) {
            return;
        }
        let separates = cell.separates();
        if ch == ' ' {
            self.give_up_on_word(now);
        } else if !separates {
            // A letter where a space belongs is refused, so one slip can't
            // shift every word after it.
            self.leave(Mark::Wrong, now);
        }
    }

    fn leave(&mut self, mark: Mark, now: f64) {
        let cell = &mut self.cells[self.pos];
        (cell.mark, cell.at) = (mark, now);
        self.pos += 1;
    }

    /// Space inside a word lines up with the next one, but a double tap at the
    /// start of a word does nothing.
    fn give_up_on_word(&mut self, now: f64) {
        if self.pos == 0 || self.cells[self.pos - 1].ch.is_whitespace() {
            return;
        }
        while self.pos < self.cells.len() && !self.cells[self.pos].separates() {
            self.cells[self.pos].tainted = true;
            self.leave(Mark::Missed, now);
        }
        // A line break still has to be typed.
        if self.expected() == Some(' ') {
            self.cells[self.pos].mark = Mark::Missed;
            self.pos += 1;
        }
    }

    fn mark_before(&self) -> Option<Mark> {
        Some(self.cells[self.pos.checked_sub(1)?].mark)
    }

    pub fn backspace(&mut self, now: f64) {
        if self.finished() {
            return;
        }
        while self.mark_before() == Some(Mark::Given) {
            self.pos -= 1;
        }
        // Letters that were skipped together come back together.
        let skipped =
            self.mark_before() == Some(Mark::Missed) && !self.cells[self.pos - 1].separates();
        while self.pos > 0 {
            self.pos -= 1;
            let cell = &mut self.cells[self.pos];
            (cell.mark, cell.at) = (Mark::Pending, now);
            if !skipped
                || self.mark_before() != Some(Mark::Missed)
                || self.cells[self.pos - 1].separates()
            {
                break;
            }
        }
        self.combo = 0;
        self.last_was_right = false;
    }

    pub fn backspace_word(&mut self, now: f64) {
        self.backspace(now);
        while self.pos > 0 && !self.cells[self.pos - 1].ch.is_whitespace() && !self.finished() {
            self.backspace(now);
        }
    }

    pub fn words_done(&self) -> (usize, usize) {
        let gaps = |cells: &[Cell]| cells.iter().filter(|cell| cell.separates()).count();
        let total = gaps(&self.cells) + 1;
        let done = if self.pos == self.cells.len() { total } else { gaps(&self.cells[..self.pos]) };
        (done, total)
    }

    pub fn wpm(&self, now: f64) -> f32 {
        let minutes = self.elapsed(now) / 60.0;
        if minutes <= 0.0 {
            return 0.0;
        }
        let right = self.cells[..self.pos].iter().filter(|cell| cell.mark == Mark::Right).count();
        (right as f64 / 5.0 / minutes) as f32
    }

    pub fn outcome(&self, now: f64) -> Outcome {
        Outcome::new(&self.strokes, self.elapsed(now) as f32, self.wpm(now))
    }
}
