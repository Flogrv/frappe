//! Short, softly plucked notes, mixed like switch samples at 48 kHz.
use std::f32::consts::TAU;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Cue {
    Miss,
    Combo,
    Finish,
    Unlock,
    Lost,
}

impl Cue {
    pub fn render(self) -> Arc<[f32]> {
        let notes: &[f32] = match self {
            Cue::Miss => &[164.81],
            Cue::Combo => &[659.25, 987.77],
            Cue::Finish => &[523.25, 659.25, 783.99],
            Cue::Unlock => &[523.25, 659.25, 783.99, 1046.5],
            Cue::Lost => &[392.0, 329.63, 261.63],
        };
        let duration = if self == Cue::Miss { 4800 } else { 14400 };
        let mut samples = vec![0.0; duration + 3600 * (notes.len() - 1)];
        for (i, hz) in notes.iter().enumerate() {
            for j in 0..duration {
                let t = j as f32 / duration as f32;
                let envelope = (t * 40.0).min(1.0) * (1.0 - t).powi(4);
                let phase = TAU * hz * j as f32 / 48000.0;
                let tone = phase.sin() + 0.18 * (phase * 2.01).sin();
                samples[i * 3600 + j] += tone * envelope * 0.32;
            }
        }
        samples.into()
    }
}
