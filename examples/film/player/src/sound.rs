//! The film's sounds, worked out in code: each is a second or less of a few waves and some noise, so all of them
//! together add no more to the file than this text does. `sounds.txt` says what in the film makes which.

use crate::film::{Cue, SCENES};

/// How loud everything is, as a share of full.
pub const VOLUME: f32 = 0.7;

/// Samples a second.
pub const RATE: u32 = 32_000;

static CUES: &str = include_str!("sounds.txt");

/// Works out a sound's samples, at [`RATE`].
pub type Make = fn() -> Vec<f32>;

/// Every sound, by name.
pub const SOUNDS: &[(&str, Make)] = &[
    ("pop", pop),
    ("boing", boing),
    ("whoosh", whoosh),
    ("step", step),
    ("thud", thud),
    ("splat", splat),
    ("tick", tick),
    ("print", print),
    ("ding", ding),
    ("crack", crack),
    ("slide", slide),
    ("click", click),
];

/// A sound to play: which of [`SOUNDS`], how loud (1 as it's made), and how fast (its pitch).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Play {
    pub sound: usize,
    pub volume: f32,
    pub speed: f32,
}

/// What makes a sound, from `sounds.txt`.
#[derive(Clone, Debug, PartialEq)]
enum When {
    /// An animation of this name starts in any scene without a rule of its own for it.
    Animation(String),
    /// One starts in this scene, between these times.
    Here(usize, String, f64, f64),
    Moment(usize, f64),
}

pub struct Sounds {
    /// What makes no sound has no [`Play`].
    cues: Vec<(When, Option<Play>)>,
    /// How many were played, to vary the ones that repeat.
    played: u32,
}

impl Default for Sounds {
    fn default() -> Sounds {
        Sounds::new()
    }
}

impl Sounds {
    pub fn new() -> Sounds {
        Sounds::read(CUES).expect("the tests read sounds.txt")
    }

    /// Reads a list of cues, as `sounds.txt` describes them.
    pub(crate) fn read(text: &str) -> Result<Sounds, String> {
        let mut cues = Vec::new();
        for line in text.lines() {
            let mut words = line.split('#').next().unwrap_or("").split_whitespace();
            let Some(first) = words.next() else { continue };
            let bad = |what: &str| format!("{what} in {line:?}");
            let when = match first.strip_prefix('@') {
                Some(name) => When::Animation(name.to_string()),
                None => {
                    let scene = SCENES
                        .iter()
                        .position(|s| s.0 == first)
                        .ok_or_else(|| bad("no such scene"))?;
                    let long = SCENES[scene].1;
                    let time = |w: &str| w.parse().ok().filter(|t| (0.0..=long).contains(t));
                    let at = words.next().ok_or_else(|| bad("no time"))?;
                    if let Some(name) = at.strip_prefix('@') {
                        let span = words.clone().next().and_then(|w| w.split_once('-'));
                        let (from, to) = match span {
                            None => (0.0, long),
                            Some((from, to)) => {
                                words.next();
                                let span = time(from).zip(time(to)).filter(|(from, to)| from < to);
                                span.ok_or_else(|| bad("no such time"))?
                            }
                        };
                        When::Here(scene, name.to_string(), from, to)
                    } else {
                        When::Moment(scene, time(at).ok_or_else(|| bad("no such time"))?)
                    }
                }
            };
            let name = words.next().ok_or_else(|| bad("no sound"))?;
            if name == "none" {
                cues.push((when, None));
                continue;
            }
            let sound = SOUNDS
                .iter()
                .position(|s| s.0 == name)
                .ok_or_else(|| bad("no such sound"))?;
            let volume = words.next().map_or(Ok(1.0), str::parse).map_err(|_| bad("no volume"))?;
            cues.push((
                when,
                Some(Play {
                    sound,
                    volume,
                    speed: 1.0,
                }),
            ));
        }
        Ok(Sounds { cues, played: 0 })
    }

    /// The sounds that what began makes, each once however many things made it.
    pub fn of(&mut self, began: &[Cue]) -> Vec<Play> {
        let mut plays: Vec<Play> = Vec::new();
        let own = |scene: &usize, name: &String| {
            let of = |when: &When| matches!(when, When::Here(s, n, ..) if s == scene && n == name);
            self.cues.iter().any(|(when, _)| of(when))
        };
        for (when, play) in self.cues.iter().filter_map(|(when, play)| Some((when, play.as_ref()?))) {
            let makes = |cue: &Cue| match (cue, when) {
                (Cue::Animation(scene, _, name), When::Animation(of)) => name == of && !own(scene, name),
                (Cue::Animation(scene, at, name), When::Here(of, wanted, from, to)) => {
                    scene == of && name == wanted && (from..=to).contains(&at)
                }
                (Cue::Moment(scene, from, to), When::Moment(of, at)) => scene == of && from < at && at <= to,
                _ => false,
            };
            if began.iter().any(makes) && !plays.iter().any(|p| p.sound == play.sound) {
                self.played = self.played.wrapping_add(1);
                // A tone up or down, so that footsteps aren't a machine's.
                let speed = [1.0, 1.08, 0.94, 1.04, 0.9][self.played as usize % 5];
                plays.push(Play { speed, ..*play });
            }
        }
        plays
    }
}

/// `seconds` of a sound: `f` gives its value at each time.
fn make(seconds: f32, mut f: impl FnMut(f32) -> f32) -> Vec<f32> {
    let count = (seconds * RATE as f32) as usize;
    (0..count)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            // Its last few milliseconds fade, so that it ends without a click.
            let end = ((seconds - t) / 0.004).min(1.0);
            (f(t) * end).clamp(-1.0, 1.0)
        })
        .collect()
}

/// White noise, the same each time.
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

/// A filter that lets through what's around a frequency (a state-variable filter).
#[derive(Default)]
struct Band {
    low: f32,
    band: f32,
}

impl Band {
    fn pass(&mut self, x: f32, frequency: f32, narrow: f32) -> f32 {
        let f = 2.0 * (std::f32::consts::PI * frequency / RATE as f32).sin();
        self.low += f * self.band;
        let high = x - self.low - narrow * self.band;
        self.band += f * high;
        self.band * narrow
    }
}

/// A sine that keeps its place in the wave while its pitch changes.
#[derive(Default)]
struct Tone(f32);

impl Tone {
    fn at(&mut self, frequency: f32) -> f32 {
        self.0 = (self.0 + frequency / RATE as f32).fract();
        (self.0 * std::f32::consts::TAU).sin()
    }
}

fn fades(t: f32, over: f32) -> f32 {
    (-t / over).exp()
}

/// Something small appears.
fn pop() -> Vec<f32> {
    let mut tone = Tone::default();
    make(0.11, |t| {
        tone.at(320.0 + 900.0 * (t / 0.05).min(1.0)) * (t / 0.003).min(1.0) * fades(t, 0.028) * 0.55
    })
}

/// Something springs into place.
fn boing() -> Vec<f32> {
    let (mut tone, mut over) = (Tone::default(), Tone::default());
    make(0.5, |t| {
        let pitch = 190.0 + 120.0 * t + 46.0 * fades(t, 0.2) * (t * 95.0).sin();
        (tone.at(pitch) * 0.7 + over.at(pitch * 2.01) * 0.25) * (t / 0.004).min(1.0) * fades(t, 0.13) * 0.6
    })
}

/// A sheet slides over the scene.
fn whoosh() -> Vec<f32> {
    let (mut noise, mut band) = (Noise(0x1234_5678), Band::default());
    make(0.42, |t| {
        let along = t / 0.42;
        let swell = (along * std::f32::consts::PI).sin().powi(2);
        band.pass(noise.next(), 380.0 + 1500.0 * swell, 0.7) * swell * 0.7
    })
}

/// A shoe on the ground.
fn step() -> Vec<f32> {
    let (mut noise, mut band, mut tone) = (Noise(0x9e37_79b9), Band::default(), Tone::default());
    make(0.07, |t| {
        let tap = band.pass(noise.next(), 1500.0, 0.6) * fades(t, 0.008);
        (tap * 0.8 + tone.at(210.0 - 900.0 * t) * fades(t, 0.016) * 0.5) * 0.4
    })
}

/// Something heavy lands.
fn thud() -> Vec<f32> {
    let (mut noise, mut band, mut tone) = (Noise(0x51ed_270b), Band::default(), Tone::default());
    make(0.34, |t| {
        let low = tone.at(62.0 + 90.0 * fades(t, 0.03)) * fades(t, 0.1);
        low * 0.85 + band.pass(noise.next(), 700.0, 0.9) * fades(t, 0.02) * 0.4
    })
}

/// The press comes down on a button.
fn splat() -> Vec<f32> {
    let (mut noise, mut wet, mut tone) = (Noise(0x0bad_cafe), Band::default(), Tone::default());
    make(0.5, |t| {
        let hit = tone.at(54.0 + 120.0 * fades(t, 0.025)) * fades(t, 0.11);
        let squelch = wet.pass(noise.next(), 500.0 + 1700.0 * fades(t, 0.07), 0.35) * fades(t, 0.09);
        hit * 0.62 + squelch * 0.7
    })
}

/// A small, dry tick.
fn tick() -> Vec<f32> {
    let (mut noise, mut band) = (Noise(0x7f4a_7c15), Band::default());
    make(0.03, |t| band.pass(noise.next(), 3200.0, 0.4) * fades(t, 0.005) * 0.7)
}

/// The printer puts out a line.
fn print() -> Vec<f32> {
    let (mut noise, mut band, mut tone) = (Noise(0x2545_f491), Band::default(), Tone::default());
    make(0.26, |t| {
        let each = t % 0.032;
        (band.pass(noise.next(), 2300.0, 0.5) * 0.7 + tone.at(420.0) * 0.12) * fades(each, 0.007) * 0.6
    })
}

/// It fits, or it's done.
fn ding() -> Vec<f32> {
    let mut tones: [Tone; 3] = Default::default();
    make(1.0, |t| {
        let [a, b, c] = &mut tones;
        let ring =
            a.at(1046.5) * fades(t, 0.24) + b.at(1568.0) * fades(t, 0.17) * 0.5 + c.at(2825.0) * fades(t, 0.05) * 0.3;
        ring * (t / 0.002).min(1.0) * 0.36
    })
}

/// A shell breaks.
fn crack() -> Vec<f32> {
    let (mut noise, mut band) = (Noise(0x6c07_8965), Band::default());
    make(0.2, |t| {
        let since = [0.0, 0.045, 0.07, 0.125]
            .iter()
            .rev()
            .find(|&&at| t >= at)
            .map_or(t, |at| t - at);
        band.pass(noise.next(), 2100.0, 0.5) * fades(since, 0.008)
    })
}

/// Something is pushed along.
fn slide() -> Vec<f32> {
    let mut tone = Tone::default();
    make(0.32, |t| {
        tone.at(260.0 + 1100.0 * t) * (t / 0.32 * std::f32::consts::PI).sin() * 0.28
    })
}

/// A switch, or a mouse.
fn click() -> Vec<f32> {
    let (mut noise, mut band) = (Noise(0x1b87_3593), Band::default());
    make(0.075, |t| {
        let since = if t < 0.045 { t } else { t - 0.045 };
        band.pass(noise.next(), 2600.0, 0.5) * fades(since, 0.004)
    })
}

/// The animations that make sounds, with their scene where the rule is for one, for the tests to look for in the film.
#[cfg(test)]
pub(crate) fn animations() -> Vec<(Option<usize>, String)> {
    let of = |(when, _): (When, Option<Play>)| match when {
        When::Animation(name) => Some((None, name)),
        When::Here(scene, name, ..) => Some((Some(scene), name)),
        When::Moment(..) => None,
    };
    Sounds::new().cues.into_iter().filter_map(of).collect()
}

/// Reads `text` as `sounds.txt`, for the tests: how many cues it has, or what's wrong with it.
#[cfg(test)]
pub(crate) fn read(text: &str) -> Result<usize, String> {
    Sounds::read(text).map(|s| s.cues.len())
}
