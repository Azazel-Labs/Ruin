//! The sound: eight voices, each two detuned oscillators and one an octave down, through a filter and an envelope.

use std::f32::consts::{PI, TAU};

/// How many notes sound at once.
pub const VOICES: usize = 8;
/// How often the filter follows its envelope, in samples.
const EVERY: u32 = 16;
/// How far the filter's envelope moves its cutoff at its full amount, in octaves.
const ENVELOPE_OCTAVES: f32 = 5.0;
/// Below this an envelope is over.
const SILENT: f32 = 1e-4;

/// Where the knobs are, in their own units.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    /// Hertz.
    pub cutoff: f32,
    pub resonance: f32,
    /// How much the envelope opens the filter, or closes it.
    pub envelope: f32,
    /// Decibels.
    pub drive: f32,
    /// 0 is a saw, 0.5 a square, 1 a thin pulse.
    pub shape: f32,
    /// Cents.
    pub detune: f32,
    pub sub: f32,
    /// Seconds.
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
    pub glide: f32,
    pub level: f32,
}

pub struct Synth {
    rate: f32,
    voices: [Voice; VOICES],
    /// How many notes were played: which voice is oldest.
    played: u64,
    /// The pitch a glide starts from.
    last: Option<f32>,
}

impl Synth {
    pub fn new(rate: f32) -> Synth {
        Synth {
            rate,
            voices: [Voice::default(); VOICES],
            played: 0,
            last: None,
        }
    }

    pub fn note_on(&mut self, note: u8, velocity: f32) {
        self.played += 1;
        let pitch = f32::from(note);
        // One that's silent, or else the oldest, let go or not.
        let free = |v: &Voice| (v.level > 0.0, v.held, v.played);
        let Some(voice) = self.voices.iter_mut().min_by_key(|v| free(v)) else {
            return;
        };
        if voice.level == 0.0 {
            *voice = Voice::default();
        }
        voice.note = note;
        voice.held = true;
        voice.rising = true;
        voice.velocity = 0.3 + 0.7 * velocity;
        voice.played = self.played;
        voice.pitch = self.last.unwrap_or(pitch);
        voice.until = 0;
        self.last = Some(pitch);
    }

    /// Lets go of a note, or with `None` of all of them.
    pub fn note_off(&mut self, note: Option<u8>) {
        for voice in self.voices.iter_mut().filter(|v| note.is_none_or(|n| v.note == n)) {
            voice.held = false;
        }
    }

    /// Ends every note at once.
    pub fn silence(&mut self) {
        self.voices = [Voice::default(); VOICES];
        self.last = None;
    }

    /// The next sample.
    pub fn next(&mut self, patch: &Patch) -> f32 {
        let rate = self.rate;
        let sum: f32 = self
            .voices
            .iter_mut()
            .filter(|v| v.level > 0.0 || v.held)
            .map(|v| v.next(patch, rate))
            .sum();
        // A little of the drive's loudness is kept: it's an effect one hears.
        let gain = 10f32.powf(patch.drive / 20.0);
        (sum * gain).tanh() / gain.powf(0.6) * patch.level
    }

    /// How many voices sound.
    pub fn sounding(&self) -> usize {
        self.voices.iter().filter(|v| v.level > 0.0).count()
    }

    /// Where the newest note has the filter now, in hertz.
    pub fn cutoff(&self) -> Option<f32> {
        let sounding = self.voices.iter().filter(|v| v.level > 0.0);
        sounding.max_by_key(|v| v.played).map(|v| v.cutoff)
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Voice {
    note: u8,
    held: bool,
    /// The envelope is in its attack.
    rising: bool,
    level: f32,
    velocity: f32,
    played: u64,
    /// In notes, on its way to `note`.
    pitch: f32,
    /// Each oscillator's place in its cycle, from 0 to 1.
    phases: [f32; 3],
    cutoff: f32,
    filter: [Filter; 2],
    /// Samples until the filter and the pitch are worked out again.
    until: u32,
    /// Cycles a sample, for each oscillator.
    steps: [f32; 3],
}

impl Voice {
    fn next(&mut self, patch: &Patch, rate: f32) -> f32 {
        self.shape_level(patch, rate);
        if self.until == 0 {
            self.until = EVERY;
            self.tune(patch, rate);
        }
        self.until -= 1;

        for (phase, step) in self.phases.iter_mut().zip(self.steps) {
            *phase = (*phase + step).fract();
        }
        let [a, b, sub] = self.phases;
        let voice = wave(a, self.steps[0], patch.shape) + wave(b, self.steps[1], patch.shape);
        let sub = (sub * TAU).sin() * patch.sub * 1.4;
        let [first, second] = &mut self.filter;
        second.next(first.next(voice * 0.5 + sub)) * self.level * self.velocity * 0.3
    }

    /// Moves the envelope on: up in a line, then down and out in curves that take about the time the knob says.
    fn shape_level(&mut self, patch: &Patch, rate: f32) {
        let towards = |level: f32, target: f32, seconds: f32| {
            level + (target - level) * (1.0 - (-4.0 / (seconds.max(0.001) * rate)).exp())
        };
        if !self.held {
            self.level = towards(self.level, 0.0, patch.release);
            if self.level < SILENT {
                self.level = 0.0;
            }
        } else if self.rising {
            self.level += 1.0 / (patch.attack.max(0.001) * rate);
            if self.level >= 1.0 {
                self.level = 1.0;
                self.rising = false;
            }
        } else {
            self.level = towards(self.level, patch.sustain, patch.decay).max(SILENT);
        }
    }

    fn tune(&mut self, patch: &Patch, rate: f32) {
        let target = f32::from(self.note);
        self.pitch = if patch.glide < 0.001 {
            target
        } else {
            target + (self.pitch - target) * (-4.0 * EVERY as f32 / (patch.glide * rate)).exp()
        };
        let apart = patch.detune / 200.0;
        let hertz = |pitch: f32| 440.0 * ((pitch - 69.0) / 12.0).exp2();
        self.steps = [self.pitch - apart, self.pitch + apart, self.pitch - 12.0].map(|p| hertz(p) / rate);

        let octaves = patch.envelope * self.level * ENVELOPE_OCTAVES;
        self.cutoff = (patch.cutoff * octaves.exp2()).clamp(20.0, (rate * 0.45).min(20_000.0));
        self.filter[0].set(self.cutoff / rate, damping(patch.resonance));
        self.filter[1].set(self.cutoff / rate, SECOND_DAMPING);
    }
}

/// How the first of the filter's halves is damped: the less, the more it rings.
fn damping(resonance: f32) -> f32 {
    1.6 * (1.0 - resonance).powf(1.3) + 0.06
}

const SECOND_DAMPING: f32 = 1.5;

/// How much the filter lets through at `hertz`, for a drawing of it: 1 is all.
pub fn response(hertz: f32, cutoff: f32, resonance: f32) -> f32 {
    let w = hertz / cutoff;
    let half = |damping: f32| 1.0 / ((1.0 - w * w).powi(2) + (damping * w).powi(2)).sqrt();
    half(damping(resonance)) * half(SECOND_DAMPING)
}

/// A state-variable low-pass filter, as Andrew Simper's "Solving the continuous SVF equations" has it: it stays in
/// tune and in one piece while its cutoff moves.
#[derive(Clone, Copy, Debug, Default)]
struct Filter {
    a: [f32; 3],
    state: [f32; 2],
}

impl Filter {
    /// `cutoff` in cycles a sample.
    fn set(&mut self, cutoff: f32, damping: f32) {
        let g = (PI * cutoff).tan();
        let a1 = 1.0 / (1.0 + g * (g + damping));
        self.a = [a1, g * a1, g * g * a1];
    }

    fn next(&mut self, input: f32) -> f32 {
        let [a1, a2, a3] = self.a;
        let [s1, s2] = self.state;
        let v3 = input - s2;
        let v1 = a1 * s1 + a2 * v3;
        let v2 = s2 + a2 * s1 + a3 * v3;
        self.state = [2.0 * v1 - s1, 2.0 * v2 - s2];
        v2
    }
}

/// An oscillator at `phase` of its cycle, `step` of it a sample: a saw, less another one that's as strong and as far
/// behind as `shape` has it, which makes a pulse.
fn wave(phase: f32, step: f32, shape: f32) -> f32 {
    let strength = (shape * 2.0).min(1.0);
    let width = 0.5 - 0.4 * (shape * 2.0 - 1.0).max(0.0);
    saw(phase, step) - strength * saw((phase + width).fract(), step)
}

/// A saw with its jump rounded over the samples beside it (a PolyBLEP), so it doesn't fold back as noise.
fn saw(phase: f32, step: f32) -> f32 {
    let round = if phase < step {
        let t = phase / step;
        t + t - t * t - 1.0
    } else if phase > 1.0 - step {
        let t = (phase - 1.0) / step;
        t * t + t + t + 1.0
    } else {
        0.0
    };
    2.0 * phase - 1.0 - round
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn patch() -> Patch {
        Patch {
            cutoff: 1400.0,
            resonance: 0.45,
            envelope: 0.4,
            drive: 6.0,
            shape: 0.0,
            detune: 0.0,
            sub: 0.0,
            attack: 0.001,
            decay: 0.4,
            sustain: 0.6,
            release: 0.05,
            glide: 0.0,
            level: 0.5,
        }
    }

    fn play(synth: &mut Synth, patch: &Patch, seconds: f32) -> Vec<f32> {
        (0..(seconds * RATE) as usize).map(|_| synth.next(patch)).collect()
    }

    #[test]
    fn a_note_sounds_at_its_pitch_and_ends() {
        let mut synth = Synth::new(RATE);
        assert!(play(&mut synth, &patch(), 0.01).iter().all(|s| *s == 0.0));
        synth.note_on(69, 1.0);
        let second = play(&mut synth, &patch(), 1.0);
        let rises = second.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
        assert!((438..=442).contains(&rises), "{rises} Hz for an A");
        assert_eq!(synth.sounding(), 1);
        synth.note_off(Some(69));
        play(&mut synth, &patch(), 0.5);
        assert_eq!(synth.sounding(), 0);
        assert!(play(&mut synth, &patch(), 0.01).iter().all(|s| *s == 0.0));
    }

    #[test]
    fn the_loudest_patch_stays_in_range() {
        let patch = Patch {
            resonance: 1.0,
            drive: 24.0,
            sub: 1.0,
            envelope: 1.0,
            level: 1.0,
            ..patch()
        };
        let mut synth = Synth::new(RATE);
        for note in 40..52 {
            synth.note_on(note, 1.0);
            let peak = play(&mut synth, &patch, 0.05)
                .into_iter()
                .map(f32::abs)
                .fold(0.0, f32::max);
            assert!(peak <= 1.0, "{peak}");
        }
        assert_eq!(synth.sounding(), VOICES);
    }

    #[test]
    fn the_newest_notes_are_kept() {
        let mut synth = Synth::new(RATE);
        for note in 60..60 + VOICES as u8 + 1 {
            synth.note_on(note, 1.0);
            play(&mut synth, &patch(), 0.01);
        }
        let mut notes = synth.voices.map(|v| v.note);
        notes.sort_unstable();
        assert_eq!(notes, [61, 62, 63, 64, 65, 66, 67, 68]);
    }

    #[test]
    fn the_curve_is_the_filters_own() {
        // A sine through the filter comes out as loud as the curve says.
        for hertz in [200.0, 900.0, 1000.0, 2500.0] {
            let [mut first, mut second] = [Filter::default(); 2];
            first.set(1000.0 / RATE, damping(0.7));
            second.set(1000.0 / RATE, SECOND_DAMPING);
            let peak = (0..RATE as usize)
                .map(|i| second.next(first.next((i as f32 * hertz / RATE * TAU).sin())))
                .skip(RATE as usize / 2)
                .fold(0.0, f32::max);
            let drawn = response(hertz, 1000.0, 0.7);
            assert!((peak / drawn - 1.0).abs() < 0.05, "{hertz} Hz: {peak}, drawn {drawn}");
        }
    }
}
