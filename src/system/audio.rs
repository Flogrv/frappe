//! Switch sounds: a small mixer that plays recorded key presses over each
//! other with as little delay as the sound server allows.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, StreamConfig};

use super::cues::Cue;
pub use super::switches::SWITCHES;
use crate::typing::Rng;

const RATE: u32 = 48_000;
/// With no key for this long the sound device is let go.
const IDLE: f64 = 60.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sound {
    /// A key in one of the rows, 0 for the digits down to 4 for the bottom.
    Key(usize),
    Space,
    Back,
    Enter,
}

impl Sound {
    fn slot(self, pressed: bool) -> usize {
        match (self, pressed) {
            (Sound::Key(row), true) => row.min(4),
            (Sound::Space, true) => 5,
            (Sound::Back, true) => 6,
            (Sound::Enter, true) => 7,
            (Sound::Key(_), false) => 8,
            (Sound::Space, false) => 9,
            (Sound::Back, false) => 10,
            (Sound::Enter, false) => 11,
        }
    }
}

/// A key going down or up, and where it is on the keyboard.
#[derive(Clone, Copy)]
pub struct KeySound {
    pub sound: Sound,
    pub pressed: bool,
    pub pan: f32,
}

/// A recording being played.
struct Voice {
    samples: Arc<[f32]>,
    at: f32,
    step: f32,
    left: f32,
    right: f32,
}

impl Voice {
    fn playing(&self) -> bool {
        (self.at as usize) + 1 < self.samples.len()
    }

    /// The next sample, for the left and right speakers.
    fn next(&mut self) -> (f32, f32) {
        if !self.playing() {
            return (0.0, 0.0);
        }
        let (at, t) = (self.at as usize, self.at.fract());
        let value = self.samples[at] * (1.0 - t) + self.samples[at + 1] * t;
        self.at += self.step;
        (value * self.left, value * self.right)
    }
}

pub struct Audio {
    stream: Option<cpal::Stream>,
    voices: Option<Sender<Voice>>,
    rate: f32,
    lost: Arc<AtomicBool>,
    last: f64,
    packs: HashMap<String, Vec<Arc<[f32]>>>,
    cues: HashMap<Cue, Arc<[f32]>>,
    rng: Rng,
    pub trouble: Option<String>,
    /// Tests and screenshots run without a sound device.
    silent: bool,
}

impl Audio {
    pub fn new(silent: bool) -> Self {
        Audio {
            stream: None,
            voices: None,
            rate: RATE as f32,
            lost: Arc::default(),
            last: 0.0,
            packs: HashMap::new(),
            cues: HashMap::new(),
            rng: Rng::from_clock(),
            trouble: None,
            silent,
        }
    }

    /// Opens the device ahead of the first key, so that key isn't late.
    pub fn wake(&mut self, now: f64) {
        self.last = now;
        if self.lost.swap(false, Ordering::Relaxed) {
            self.stream = None;
        }
        if self.silent || self.stream.is_some() {
            return;
        }
        match open(&self.lost) {
            Ok((stream, voices, rate)) => {
                (self.stream, self.voices, self.rate) = (Some(stream), Some(voices), rate);
                self.trouble = None;
            }
            Err(error) => self.trouble = Some(error.to_string()),
        }
    }

    /// Lets go of the device when nobody is typing. Returns when to ask again.
    pub fn rest(&mut self, now: f64, focused: bool) -> Option<f64> {
        self.stream.as_ref()?;
        let left = self.last + if focused { IDLE } else { 2.0 } - now;
        if left <= 0.0 {
            (self.stream, self.voices) = (None, None);
            return None;
        }
        Some(left)
    }

    /// `pan` runs from -1 at the left edge of the keyboard to 1 at the right.
    pub fn play(&mut self, press: KeySound, switch: &str, volume: u32, now: f64) {
        if self.silent || volume == 0 || switch == "off" {
            return;
        }
        self.wake(now);
        let Some(samples) = self.recording(switch, press.sound.slot(press.pressed)) else { return };
        // No two presses of a real key sound the same.
        let pitch = 0.97 + 0.06 * self.rng.unit();
        let loud = (volume as f32 / 100.0).powi(2) * (0.88 + 0.24 * self.rng.unit());
        let pan = press.pan.clamp(-1.0, 1.0) * 0.3;
        let voice = Voice {
            samples,
            at: 0.0,
            step: pitch * RATE as f32 / self.rate,
            left: loud * (1.0 - pan).min(1.0),
            right: loud * (1.0 + pan).min(1.0),
        };
        if let Some(voices) = &self.voices {
            let _ = voices.send(voice);
        }
    }

    pub fn cue(&mut self, cue: Cue, volume: u32, now: f64) {
        if self.silent || volume == 0 {
            return;
        }
        self.wake(now);
        let samples = self.cues.entry(cue).or_insert_with(|| cue.render()).clone();
        let gain = (volume.min(100) as f32 / 100.0).powi(2);
        let voice =
            Voice { samples, at: 0.0, step: RATE as f32 / self.rate, left: gain, right: gain };
        if let Some(voices) = &self.voices {
            let _ = voices.send(voice);
        }
    }

    /// Decodes a switch the first time it is heard.
    fn recording(&mut self, switch: &str, slot: usize) -> Option<Arc<[f32]>> {
        if !self.packs.contains_key(switch) {
            let pack = SWITCHES.iter().find(|pack| pack.0 == switch)?;
            self.packs.insert(switch.into(), pack.2.iter().map(|wav| decode(wav)).collect());
        }
        Some(self.packs[switch][slot].clone())
    }
}

/// The recordings are all 48 kHz mono 16-bit, after a 44-byte header.
pub fn decode(wav: &[u8]) -> Arc<[f32]> {
    let (samples, _) = wav[44..].as_chunks();
    samples.iter().map(|bytes| i16::from_le_bytes(*bytes) as f32 / 32768.0).collect()
}

type Opened = (cpal::Stream, Sender<Voice>, f32);

fn open(lost: &Arc<AtomicBool>) -> Result<Opened, Box<dyn std::error::Error>> {
    let device = cpal::default_host().default_output_device().ok_or("no output device")?;
    let usual = device.default_output_config()?;
    let quick =
        StreamConfig { channels: 2, sample_rate: RATE, buffer_size: BufferSize::Fixed(256) };
    let safe = StreamConfig {
        channels: usual.channels(),
        sample_rate: usual.sample_rate(),
        buffer_size: BufferSize::Default,
    };
    start(&device, quick, lost).or_else(|_| start(&device, safe, lost))
}

fn start(
    device: &cpal::Device,
    config: StreamConfig,
    lost: &Arc<AtomicBool>,
) -> Result<Opened, Box<dyn std::error::Error>> {
    let (sender, receiver) = channel();
    let mut voices = Vec::with_capacity(64);
    let (channels, rate) = (config.channels as usize, config.sample_rate as f32);
    let lost = lost.clone();
    let stream = device.build_output_stream(
        config,
        move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
            mix(out, channels, &receiver, &mut voices)
        },
        move |error| {
            if device_is_gone(&error) {
                lost.store(true, Ordering::Relaxed);
            }
        },
        None,
    )?;
    stream.play()?;
    Ok((stream, sender, rate))
}

/// A dropout or a refused realtime priority is survivable; anything else means
/// the device has to be opened again.
fn device_is_gone(error: &cpal::Error) -> bool {
    !matches!(error.kind(), cpal::ErrorKind::Xrun | cpal::ErrorKind::RealtimeDenied)
}

fn mix(out: &mut [f32], channels: usize, arrivals: &Receiver<Voice>, voices: &mut Vec<Voice>) {
    voices.extend(arrivals.try_iter());
    for frame in out.chunks_mut(channels) {
        let (mut left, mut right) = (0.0, 0.0);
        for (l, r) in voices.iter_mut().map(Voice::next) {
            left += l;
            right += r;
        }
        // Fast typing piles presses up; round the peaks off instead of clipping.
        write_frame(frame, left.tanh(), right.tanh());
    }
    voices.retain(Voice::playing);
}

fn write_frame(frame: &mut [f32], left: f32, right: f32) {
    match frame {
        [mono] => *mono = (left + right) * 0.5,
        [l, r, rest @ ..] => {
            (*l, *r) = (left, right);
            rest.fill(0.0);
        }
        [] => {}
    }
}
