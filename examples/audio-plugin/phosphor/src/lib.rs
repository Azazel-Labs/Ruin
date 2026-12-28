//! Phosphor: a small synthesizer, as a VST3 and CLAP plugin whose window is a Ruin page.
//!
//! [`synth`] makes the sound and knows nothing of plugins or pages, [`panel`] is the window, and [`link`] is all that
//! passes from the one to the other. This file is what the host sees: the parameters, and the audio going out.

pub mod link;
pub mod panel;
pub mod synth;

use std::sync::Arc;

use nice_plug::prelude::*;
use nice_plug_ruin::{EditorSize, RuinEditor};

use link::Link;
use synth::{Patch, Synth};

pub struct Phosphor {
    params: Arc<PhosphorParams>,
    synth: Synth,
    link: Arc<Link>,
}

/// The knobs.
#[derive(Params)]
pub struct PhosphorParams {
    #[persist = "editor-size"]
    pub editor: EditorSize,

    #[id = "cutoff"]
    pub cutoff: FloatParam,
    #[id = "resonance"]
    pub resonance: FloatParam,
    #[id = "envelope"]
    pub envelope: FloatParam,
    #[id = "drive"]
    pub drive: FloatParam,

    #[id = "shape"]
    pub shape: FloatParam,
    #[id = "detune"]
    pub detune: FloatParam,
    #[id = "sub"]
    pub sub: FloatParam,

    #[id = "attack"]
    pub attack: FloatParam,
    #[id = "decay"]
    pub decay: FloatParam,
    #[id = "sustain"]
    pub sustain: FloatParam,
    #[id = "release"]
    pub release: FloatParam,

    #[id = "glide"]
    pub glide: FloatParam,
    #[id = "level"]
    pub level: FloatParam,
}

impl Default for PhosphorParams {
    fn default() -> PhosphorParams {
        let percent = |name: &str, default: f32| {
            FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_smoother(SmoothingStyle::Linear(20.0))
                .with_unit(" %")
                .with_value_to_string(formatters::v2s_f32_percentage(0))
                .with_string_to_value(formatters::s2v_f32_percentage())
        };
        let time = |name: &str, default: f32, min: f32, max: f32| {
            let factor = FloatRange::skew_factor(-2.2);
            FloatParam::new(name, default, FloatRange::Skewed { min, max, factor })
                .with_value_to_string(Arc::new(time_to_text))
                .with_string_to_value(Arc::new(text_to_time))
        };
        PhosphorParams {
            editor: EditorSize::default(),
            cutoff: FloatParam::new(
                "Cutoff",
                1400.0,
                FloatRange::Skewed {
                    min: 30.0,
                    max: 18_000.0,
                    factor: FloatRange::skew_factor(-2.2),
                },
            )
            .with_smoother(SmoothingStyle::Logarithmic(20.0))
            .with_value_to_string(formatters::v2s_f32_hz_then_khz(2))
            .with_string_to_value(formatters::s2v_f32_hz_then_khz()),
            resonance: percent("Resonance", 0.45),
            envelope: FloatParam::new("Filter envelope", 0.4, FloatRange::Linear { min: -1.0, max: 1.0 })
                .with_smoother(SmoothingStyle::Linear(20.0))
                .with_unit(" %")
                .with_value_to_string(formatters::v2s_f32_percentage(0))
                .with_string_to_value(formatters::s2v_f32_percentage()),
            drive: FloatParam::new("Drive", 6.0, FloatRange::Linear { min: 0.0, max: 24.0 })
                .with_smoother(SmoothingStyle::Linear(20.0))
                .with_step_size(0.1)
                .with_unit(" dB"),
            shape: FloatParam::new("Shape", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_smoother(SmoothingStyle::Linear(20.0))
                .with_value_to_string(Arc::new(shape_to_text))
                .with_string_to_value(Arc::new(text_to_shape)),
            detune: FloatParam::new("Detune", 12.0, FloatRange::Linear { min: 0.0, max: 50.0 })
                .with_step_size(0.1)
                .with_unit(" ct"),
            sub: percent("Sub", 0.35),
            attack: time("Attack", 0.006, 0.001, 4.0),
            decay: time("Decay", 0.42, 0.005, 6.0),
            sustain: percent("Sustain", 0.6),
            release: time("Release", 0.26, 0.005, 8.0),
            glide: time("Glide", 0.0, 0.0, 1.0),
            level: FloatParam::new(
                "Level",
                util::db_to_gain(-6.0),
                FloatRange::Skewed {
                    min: util::db_to_gain(-60.0),
                    max: util::db_to_gain(6.0),
                    factor: FloatRange::gain_skew_factor(-60.0, 6.0),
                },
            )
            .with_smoother(SmoothingStyle::Logarithmic(20.0))
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_gain_to_db(1))
            .with_string_to_value(formatters::s2v_f32_gain_to_db()),
        }
    }
}

impl PhosphorParams {
    /// The knobs where they are, `smoothed` as the audio wants them, a sample at a time.
    fn patch(&self) -> Patch {
        Patch {
            cutoff: self.cutoff.smoothed.next(),
            resonance: self.resonance.smoothed.next(),
            envelope: self.envelope.smoothed.next(),
            drive: self.drive.smoothed.next(),
            shape: self.shape.smoothed.next(),
            detune: self.detune.value(),
            sub: self.sub.smoothed.next(),
            attack: self.attack.value(),
            decay: self.decay.value(),
            sustain: self.sustain.smoothed.next(),
            release: self.release.value(),
            glide: self.glide.value(),
            level: self.level.smoothed.next(),
        }
    }
}

fn time_to_text(seconds: f32) -> String {
    if seconds >= 1.0 {
        format!("{seconds:.2} s")
    } else {
        format!("{:.0} ms", seconds * 1000.0)
    }
}

/// `250`, `250 ms` or `1.5 s`.
fn text_to_time(text: &str) -> Option<f32> {
    let text = text.trim().to_ascii_lowercase();
    let (number, unit) = match text.strip_suffix("ms") {
        Some(number) => (number, 0.001),
        None => text.strip_suffix('s').map_or((&*text, 0.001), |number| (number, 1.0)),
    };
    Some(number.trim().parse::<f32>().ok()? * unit)
}

const SHAPES: [(&str, f32); 3] = [("Saw", 0.0), ("Square", 0.5), ("Pulse", 1.0)];

fn shape_to_text(shape: f32) -> String {
    let named = SHAPES.iter().find(|(_, at)| (shape - at).abs() < 0.005);
    named.map_or_else(|| format!("{:.0} %", shape * 100.0), |(name, _)| (*name).to_owned())
}

fn text_to_shape(text: &str) -> Option<f32> {
    let text = text.trim();
    let named = SHAPES.iter().find(|(name, _)| name.eq_ignore_ascii_case(text));
    let percent = || text.trim_end_matches('%').trim().parse::<f32>().ok().map(|p| p / 100.0);
    named.map(|(_, at)| *at).or_else(percent)
}

impl Default for Phosphor {
    fn default() -> Phosphor {
        Phosphor {
            params: Arc::default(),
            synth: Synth::new(48_000.0),
            link: Arc::default(),
        }
    }
}

impl Plugin for Phosphor {
    const NAME: &'static str = "Phosphor";
    const VENDOR: &'static str = "Azazel Labs";
    const URL: &'static str = "https://github.com/Azazel-Labs/Ruin";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_output_channels: Some(new_nonzero_u32(2)),
        ..AudioIOLayout::const_default()
    }];
    const MIDI_INPUT: MidiConfig = MidiConfig::Basic;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type Editor = RuinEditor<PhosphorParams>;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _: AsyncExecutor<Self>) -> Option<RuinEditor<PhosphorParams>> {
        let page = panel::page(self.link.clone());
        Some(RuinEditor::new(page, self.params.clone(), self.params.editor.clone()))
    }

    fn activate(&mut self, _: &AudioIOLayout, config: &BufferConfig, _: &mut impl ActivateContext<Self>) -> bool {
        self.synth = Synth::new(config.sample_rate);
        self.link.set_sample_rate(config.sample_rate);
        true
    }

    fn reset(&mut self) {
        self.synth.silence();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let mut event = context.next_event();
        for (at, mut channels) in buffer.iter_samples().enumerate() {
            while let Some(e) = event.filter(|e| e.timing() as usize <= at) {
                match e {
                    NoteEvent::NoteOn { key, velocity, .. } => {
                        if let Some(note) = key.number() {
                            self.synth.note_on(note, velocity);
                        }
                    }
                    NoteEvent::NoteOff { key, .. } => self.synth.note_off(key.number()),
                    NoteEvent::Choke { .. } => self.synth.silence(),
                    _ => {}
                }
                event = context.next_event();
            }
            let sample = self.synth.next(&self.params.patch());
            self.link.push(sample);
            for channel in channels.iter_mut() {
                *channel = sample;
            }
        }
        self.link.set_sounding(self.synth.sounding(), self.synth.cutoff());
        ProcessStatus::KeepAlive
    }
}

impl ClapPlugin for Phosphor {
    const CLAP_ID: &'static str = "com.azazel-labs.phosphor";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("A small synthesizer whose window is a Ruin page");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] =
        &[ClapFeature::Instrument, ClapFeature::Synthesizer, ClapFeature::Stereo];
}

impl Vst3Plugin for Phosphor {
    const VST3_CLASS_ID: [u8; 16] = *b"RuinPhosphorSyn1";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}

nice_export_clap!(Phosphor);
nice_export_vst3!(Phosphor);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_knob_shows_can_be_typed_back() {
        for (seconds, text) in [(0.006, "6 ms"), (0.42, "420 ms"), (2.5, "2.50 s")] {
            assert_eq!(time_to_text(seconds), text);
            assert!((text_to_time(text).unwrap() - seconds).abs() < 1e-6);
        }
        assert_eq!(text_to_time("250"), Some(0.25));
        assert_eq!(text_to_time("soon"), None);
        for (shape, text) in [(0.0, "Saw"), (0.5, "Square"), (0.3, "30 %")] {
            assert_eq!(shape_to_text(shape), text);
            assert_eq!(text_to_shape(text), Some(shape));
        }
    }
}
