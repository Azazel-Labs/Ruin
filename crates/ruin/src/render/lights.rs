//! Colors brighter than white, for an HDR renderer: a palette of them beside the records.
//!
//! Every record holds a color in 32 bits ([`pack`]), and stays that size: only a core that keeps light past white
//! ([`RenderCore::set_keeps_light`]) puts the few colors that are brighter in a palette of its own, and in the record says
//! which. Such a word has an alpha of a 255th, which no color there is packed with: one that is a 255th opaque goes in
//! the palette too. So whatever asks a word whether it's opaque, or clear, is told that it's neither.
//!
//! The shader reads the palette from a texture ([`LIGHTS_WIDTH`] colors to a row, `lights.wgsl`): the WebGPU limits
//! Ruin keeps to have no storage buffer to spare.

use super::*;
use crate::Change;
use crate::hash::FastMap;

/// The palette's colors in a row of its texture.
pub const LIGHTS_WIDTH: u32 = 256;
/// The colors a patch may leave the palette with: past it, the next is a full build, which starts it again.
const ROOM: usize = 16 * LIGHTS_WIDTH as usize;
/// The most it holds: what's past it is drawn as white is, clipped.
const MOST: usize = 256 * LIGHTS_WIDTH as usize;
/// The alpha of a word that names a color of the palette.
const NAMED: u32 = 1;

/// The palette of a core that keeps light past white, or nothing.
#[derive(Default)]
pub(crate) struct Lights {
    on: bool,
    /// Straight colors, sRGB-encoded, past 1 along its curve.
    colors: Vec<[f32; 4]>,
    /// By a color's bits, where it is; those that move with the clock aren't in it.
    index: FastMap<[u32; 4], u32>,
    /// The first color a backend hasn't got as it is now.
    changed_from: usize,
    /// The transitions through a color past white, which are worked out here each frame (`light_tracks`): the
    /// transition, and where its colors are, up to four.
    tracks: Vec<(u32, u32)>,
    /// Whether an effect's shapes are past white: they say so themselves (`crate::fx::Instance`).
    pub(crate) effects: bool,
}

impl Lights {
    /// Whether this core keeps light past white.
    #[inline]
    pub(crate) fn on(&self) -> bool {
        self.on
    }

    /// `c` as the records hold it: packed to 8 bits a channel, or where it is in the palette.
    #[inline]
    pub(crate) fn pack(&mut self, c: Color) -> u32 {
        if !self.on {
            return pack(c);
        }
        self.pack_light(c)
    }

    /// The four colors of a border as the records hold them: `light` when one is past white, else `colors`.
    #[inline]
    pub(crate) fn border(&mut self, colors: &[Rgba8; 4], light: Option<&[Color; 4]>) -> [u32; 4] {
        if !self.on {
            return colors.map(|c| c.0);
        }
        match light {
            Some(light) => light.map(|c| self.pack_light(c)),
            None => colors.map(|c| self.pack_light(c.color())),
        }
    }

    fn pack_light(&mut self, c: Color) -> u32 {
        let word = pack(c);
        // A clear color is clear however bright.
        if word >> 24 == 0 || (word >> 24 != NAMED && !c.is_past_white()) {
            return word;
        }
        let color = [c.r, c.g, c.b, c.a];
        let bits = color.map(f32::to_bits);
        if let Some(&k) = self.index.get(&bits) {
            return name(k);
        }
        if self.colors.len() >= MOST {
            return word;
        }
        let k = self.colors.len() as u32;
        self.colors.push(color);
        self.index.insert(bits, k);
        name(k)
    }

    /// Starts the palette again, for a full build.
    pub(crate) fn clear(&mut self) {
        self.colors.clear();
        self.index.clear();
        self.tracks.clear();
        self.changed_from = 0;
    }

    /// A backend has every color as it is now.
    pub(crate) fn clear_writes(&mut self) {
        self.changed_from = self.colors.len();
    }

    /// Whether patches left it with more colors than it should have.
    pub(crate) fn outgrown(&self) -> bool {
        self.colors.len() > ROOM
    }

    /// Room for `n` colors that move with the clock, black till they're set, or `None` when it's full.
    fn slots(&mut self, n: usize) -> Option<u32> {
        let at = self.colors.len();
        (at + n <= MOST).then(|| {
            self.colors.resize(at + n, [0.0; 4]);
            at as u32
        })
    }

    /// Sets color `k` to `c`.
    fn set(&mut self, k: u32, c: Color) {
        let (k, color) = (k as usize, [c.r, c.g, c.b, c.a]);
        if self.colors[k] != color {
            self.colors[k] = color;
            self.changed_from = self.changed_from.min(k);
        }
    }
}

/// The word that names color `k` of the palette.
fn name(k: u32) -> u32 {
    NAMED << 24 | k
}

/// Whether `word`, of a core that keeps light past white, names a color of its palette.
pub(crate) fn named(word: u32) -> bool {
    word >> 24 == NAMED
}

/// The colors in `value`, up to four, and how many.
fn colors_of(value: &AnimatedValue) -> ([Color; 4], usize) {
    match value {
        AnimatedValue::Colors(c) => (*c, 4),
        AnimatedValue::ShadowItem(s) => ([s.value.color; 4], 1),
        AnimatedValue::FilterData(v) => (
            [v.color.unwrap_or(Color::TRANSPARENT); 4],
            usize::from(v.color.is_some()),
        ),
        _ => ([Color::TRANSPARENT; 4], 0),
    }
}

/// Whether transition `t` goes through a color past white.
fn is_light(t: &Track) -> bool {
    let light = |v: &AnimatedValue| {
        let (colors, n) = colors_of(v);
        colors[..n].iter().any(|c| c.is_past_white())
    };
    let stops = t.animation.as_ref().map_or(&[][..], |a| &a.stops[..]);
    light(&t.from) || light(&t.to) || stops.iter().any(|s| light(&s.value))
}

impl RenderCore {
    /// Whether colors brighter than white (`color(srgb-linear 4 2 1)`) are kept as they are, for a float target,
    /// rather than clipped to it: off at first. The shader that draws them is [`shaders::hdr`]'s, with the palette
    /// ([`RenderCore::lights`]) bound. Pictures brighter than white come as half floats
    /// ([`TextureWrite::light`](crate::render::TextureWrite::light)). Set it before anything is prepared.
    pub fn set_keeps_light(&mut self, on: bool) -> Change {
        if self.lights.on == on {
            return Change::Unchanged;
        }
        let _ = self.fx.set_keeps_light(on);
        self.atlas.textures.keep_light(on);
        self.lights = Lights {
            on,
            ..Lights::default()
        };
        Change::Changed
    }

    /// The palette of colors brighter than white, as the shader reads it: straight sRGB-encoded colors, past 1 along
    /// the curve, [`LIGHTS_WIDTH`] to a row of its texture.
    pub fn lights(&self) -> &[[f32; 4]] {
        &self.lights.colors
    }

    /// Whether anything prepared is brighter than white, a color or a picture: with nothing, an HDR page has nothing to bloom. (A canvas or
    /// a texture of the host's may be all the same.)
    pub fn has_light(&self) -> bool {
        !self.lights.colors.is_empty() || self.lights.effects || self.atlas.textures.has_light()
    }

    /// The first color of the palette that changed since [`RenderCore::clear_writes`], if any did: a backend copies it
    /// and those after it to its texture.
    pub fn lights_changed(&self) -> Option<usize> {
        let from = self.lights.changed_from;
        (from < self.lights.colors.len()).then_some(from)
    }

    /// Gives each transition through a color past white a place in the palette, which its record names: the shader
    /// mixes 8-bit colors alone.
    pub(crate) fn find_light_tracks(&mut self) {
        self.lights.tracks.clear();
        if !self.lights.on {
            return;
        }
        for k in 0..self.cpu_tracks.len() {
            if is_light(&self.cpu_tracks[k])
                && let Some(at) = self.lights.slots(4)
            {
                self.lights.tracks.push((k as u32, at));
            }
        }
        self.move_lights(self.track_time);
    }

    /// Sets the transitions through colors past white to where they are at `seconds`: their colors in the palette,
    /// and their records to hold still there. Returns the records that changed, if any did.
    pub(crate) fn move_lights(&mut self, seconds: f64) -> Option<Range<usize>> {
        let mut changed: Option<Range<usize>> = None;
        let tracks = std::mem::take(&mut self.lights.tracks);
        for &(k, at) in &tracks {
            let t = &self.cpu_tracks[k as usize];
            let now = t.at(seconds);
            let (colors, n) = colors_of(&now);
            for (i, c) in colors[..n].iter().enumerate() {
                self.lights.set(at + i as u32, *c);
            }
            let still = Track {
                from: now.clone(),
                to: now,
                animation: None,
                easing: Easing::LINEAR,
                duration: 0.0,
                ..t.clone()
            };
            let mut record = TrackRecord::of(&still, self.track_base, 0, &mut Vec::new());
            let words: [u32; 4] = std::array::from_fn(|i| name(at + i as u32));
            match &still.to {
                AnimatedValue::Colors(_) => (record.from, record.to) = (words, words),
                _ if n > 0 => (record.extra_from[0], record.extra_to[0]) = (words[0], words[0]),
                _ => {}
            }
            let r = 1 + k as usize;
            if bytemuck::bytes_of(&self.track_records[r]) != bytemuck::bytes_of(&record) {
                self.track_records[r] = record;
                changed = Some(changed.map_or(r..r + 1, |c| c.start.min(r)..c.end.max(r + 1)));
            }
        }
        self.lights.tracks = tracks;
        changed
    }
}
