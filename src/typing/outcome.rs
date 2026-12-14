//! How a run went, worked out from its keystrokes.

/// One keystroke, in active seconds since the start.
#[derive(Clone, Copy)]
pub struct Stroke {
    pub at: f32,
    pub right: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub wpm: f32,
    pub raw: f32,
    pub accuracy: f32,
    pub consistency: f32,
    pub seconds: f32,
    pub right: u32,
    pub wrong: u32,
    /// Net speed so far, at the end of each second.
    pub pace: Vec<f32>,
    /// How many mistakes fell in each second.
    pub slips: Vec<u32>,
}

impl Outcome {
    pub fn new(strokes: &[Stroke], seconds: f32, wpm: f32) -> Self {
        let total = strokes.len();
        let right = strokes.iter().filter(|stroke| stroke.right).count();
        let good = per_second(strokes, seconds, |stroke| stroke.right);
        Outcome {
            wpm,
            raw: total as f32 / 5.0 / (seconds / 60.0).max(1e-6),
            accuracy: if total > 0 { right as f32 * 100.0 / total as f32 } else { 100.0 },
            consistency: consistency(&per_second(strokes, seconds, |_| true)),
            seconds,
            right: right as u32,
            wrong: (total - right) as u32,
            pace: pace(&good, seconds),
            slips: per_second(strokes, seconds, |stroke| !stroke.right),
        }
    }
}

fn per_second(strokes: &[Stroke], seconds: f32, counts: fn(&Stroke) -> bool) -> Vec<u32> {
    let mut bins = vec![0; (seconds.ceil() as usize).max(1)];
    let last = bins.len() - 1;
    for stroke in strokes.iter().filter(|stroke| counts(stroke)) {
        bins[(stroke.at as usize).min(last)] += 1;
    }
    bins
}

fn pace(good: &[u32], seconds: f32) -> Vec<f32> {
    let mut sum = 0;
    let speed = |(i, n): (usize, &u32)| {
        sum += n;
        sum as f32 * 12.0 / ((i + 1) as f32).min(seconds.max(0.5))
    };
    good.iter().enumerate().map(speed).collect()
}

/// 100 for the same number of keys every second, less the more they vary.
fn consistency(keys: &[u32]) -> f32 {
    // The last second is usually cut short, so it would read as a stumble.
    let whole = if keys.len() > 2 { &keys[..keys.len() - 1] } else { keys };
    let count = whole.len() as f32;
    let mean = whole.iter().sum::<u32>() as f32 / count;
    if mean == 0.0 {
        return 100.0;
    }
    let variance = whole.iter().map(|&n| (n as f32 - mean).powi(2)).sum::<f32>() / count;
    100.0 * (1.0 - (variance.sqrt() / mean).tanh())
}
