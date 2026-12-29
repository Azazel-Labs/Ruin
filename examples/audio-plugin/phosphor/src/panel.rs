//! The window: `ui/page.html` and `ui/page.css`, with the scope, the needle and the lamps moved to the sound.

use std::fmt::Write;
use std::sync::Arc;

use nice_plug::prelude::Param;
use nice_plug_ruin::Page;
use ruin::document::ElementDef;
use ruin::{Document, NodeId};

use crate::PhosphorParams;
use crate::link::Link;
use crate::synth::{VOICES, response};

/// The page's size, in CSS pixels.
const SIZE: (f32, f32) = (940.0, 560.0);

/// The scope's screen, in its own units: across from `LEFT`, `WIDE`, with the wave around `WAVE` and the filter's
/// curve on `CURVE`.
const LEFT: f32 = 33.0;
const WIDE: f32 = 200.0;
const WAVE: f32 = 108.0;
const WAVE_HIGH: f32 = 74.0;
const CURVE: f32 = 196.0;
const CURVE_HIGH: f32 = 1.7;
/// Points across each.
const POINTS: usize = 160;
/// How much sound the scope shows, in seconds, and how far back it looks for where the wave starts over.
const SHOWN: f32 = 0.016;
const SOUGHT: f32 = 0.03;

/// How long the needle takes to get most of the way, in seconds, as a VU meter's does.
const NEEDLE: f32 = 0.09;
/// The needle's rest, and the sound that reaches 0 VU, in decibels.
const REST: f32 = -30.0;
const ZERO: f32 = -14.0;

pub fn page(link: Arc<Link>) -> Page<PhosphorParams> {
    let knob = ElementDef::new()
        .template(include_str!("../ui/knob.html"))
        .attr("role", "slider");
    Page::new(SIZE, include_str!("../ui/page.html"), include_str!("../ui/page.css"))
        .live(concat!(env!("CARGO_MANIFEST_DIR"), "/ui"))
        .knob("plug-knob", knob)
        .param("cutoff", |p: &PhosphorParams| &p.cutoff)
        .param("resonance", |p: &PhosphorParams| &p.resonance)
        .param("envelope", |p: &PhosphorParams| &p.envelope)
        .param("drive", |p: &PhosphorParams| &p.drive)
        .param("shape", |p: &PhosphorParams| &p.shape)
        .param("detune", |p: &PhosphorParams| &p.detune)
        .param("sub", |p: &PhosphorParams| &p.sub)
        .param("attack", |p: &PhosphorParams| &p.attack)
        .param("decay", |p: &PhosphorParams| &p.decay)
        .param("sustain", |p: &PhosphorParams| &p.sustain)
        .param("release", |p: &PhosphorParams| &p.release)
        .param("glide", |p: &PhosphorParams| &p.glide)
        .param("level", |p: &PhosphorParams| &p.level)
        .animate(move |doc| {
            let mut show = Show::new(doc, link.clone());
            move |doc: &mut Document, params: &PhosphorParams, passed: f32| show.frame(doc, params, passed)
        })
}

/// The parts of the page that follow the sound.
struct Show {
    link: Arc<Link>,
    wave: Option<NodeId>,
    curve: Option<NodeId>,
    needle: Option<NodeId>,
    lamps: Vec<NodeId>,
    /// Where the needle is, in decibels over 0 VU.
    level: f32,
    /// The curve that's drawn: its cutoff and resonance.
    drawn: (f32, f32),
    samples: Vec<f32>,
    points: String,
}

impl Show {
    fn new(doc: &Document, link: Arc<Link>) -> Show {
        let lamp = |i| doc.element_by_id(&format!("lamp-{i}"));
        Show {
            link,
            wave: doc.element_by_id("wave"),
            curve: doc.element_by_id("curve"),
            needle: doc.element_by_id("needle"),
            lamps: (1..=VOICES).filter_map(lamp).collect(),
            level: REST,
            drawn: (0.0, 0.0),
            samples: Vec::new(),
            points: String::new(),
        }
    }

    /// Moves everything to where the sound is now. Returns whether there is any.
    fn frame(&mut self, doc: &mut Document, params: &PhosphorParams, passed: f32) -> bool {
        let sounding = self.link.sounding();
        for (i, &lamp) in self.lamps.iter().enumerate() {
            doc.set_class(lamp, "on", i < sounding);
        }

        let rate = self.link.sample_rate();
        let shown = (SHOWN * rate) as usize;
        self.samples.resize(shown + (SOUGHT * rate) as usize, 0.0);
        self.link.last(&mut self.samples);
        self.draw_wave(doc, shown);

        let resonance = params.resonance.modulated_plain_value();
        let cutoff = self.link.cutoff();
        self.draw_curve(doc, cutoff.unwrap_or(params.cutoff.modulated_plain_value()), resonance);

        let power = self.samples.iter().map(|s| s * s).sum::<f32>() / self.samples.len() as f32;
        let level = (10.0 * power.max(1e-9).log10() - ZERO).max(REST);
        self.level += (level - self.level) * (1.0 - (-passed / NEEDLE).exp());
        if (level - self.level).abs() < 0.05 {
            self.level = level;
        }
        if let Some(needle) = self.needle {
            let turn = format!("{:.2}deg", angle(self.level));
            doc.set_style(needle, "rotate", Some(&turn)).expect("an angle");
        }
        sounding > 0 || self.level > REST
    }

    /// The sound, from a place where it rises through the middle, so that it stands still.
    fn draw_wave(&mut self, doc: &mut Document, shown: usize) {
        let sought = self.samples.len() - shown;
        let rises = |i: &usize| self.samples[*i] <= 0.0 && self.samples[*i + 1] > 0.0;
        let steepest = |i: &usize| self.samples[*i + 1] - self.samples[*i];
        let from = (0..sought)
            .filter(rises)
            .max_by(|a, b| steepest(a).total_cmp(&steepest(b)))
            .unwrap_or(0);
        self.points.clear();
        for i in 0..=POINTS {
            let sample = self.samples[from + i * (shown - 1) / POINTS];
            let x = LEFT + WIDE * i as f32 / POINTS as f32;
            let _ = write!(self.points, "{x:.1},{:.1} ", WAVE - sample * WAVE_HIGH);
        }
        if let Some(wave) = self.wave {
            doc.set_attr(wave, "points", Some(&self.points));
        }
    }

    /// The filter's response, from 20 Hz to 20 kHz.
    fn draw_curve(&mut self, doc: &mut Document, cutoff: f32, resonance: f32) {
        if self.drawn == (cutoff, resonance) {
            return;
        }
        self.drawn = (cutoff, resonance);
        self.points.clear();
        for i in 0..=POINTS {
            let across = i as f32 / POINTS as f32;
            let decibels = 20.0 * response(20.0 * 1000f32.powf(across), cutoff, resonance).log10();
            let y = CURVE - decibels.clamp(-40.0, 30.0) * CURVE_HIGH;
            let _ = write!(self.points, "{:.1},{y:.1} ", LEFT + WIDE * across);
        }
        if let Some(curve) = self.curve {
            doc.set_attr(curve, "points", Some(&self.points));
        }
    }
}

/// Where a VU meter's needle points at `level` decibels: by voltage, so the loud end has the room.
fn angle(level: f32) -> f32 {
    let volts = |level: f32| 10f32.powf(level / 20.0);
    let (low, high) = (0.063, volts(3.0));
    -47.0 + 94.0 * ((volts(level) - low) / (high - low)).clamp(-0.03, 1.04)
}
