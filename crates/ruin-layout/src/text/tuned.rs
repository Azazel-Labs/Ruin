//! Fonts past a family's weight and style: which of its faces is nearest what text asks for, a variable font's other
//! axes, how big it's drawn for its size, and bold letters made of a font that has none.

use super::system::Axis;
use super::*;
use crate::style::computed::{
    ComputedStyle, FontDetails, FontFeatureSettings, FontSizeAdjust, FontStyle, FontVariations, StyleSynthesis,
};
use crate::style::font_face::{FaceMetrics, FaceStyle, FontFaceRule};
use glyphux_gpu::glyphux::color::FontPalette;
use glyphux_gpu::glyphux::io::font::{Font, FontScaling};

/// The least weight that's bold: text of it or more in a family whose faces are all lighter has its letters thickened.
const BOLD: u16 = 600;

/// How much thicker made bold letters are than the font's own, in em, half on each side of a stroke.
const THICKER: f32 = 1.0 / 24.0;

/// The most a font is drawn bigger than its size.
const MOST: f32 = 1000.0;

/// Where a variable font's axes are, by tag; the numbers as their bits, to tell instances apart by.
type Axes = Box<[([u8; 4], u32)]>;

/// An instance of a face that isn't the face at a weight alone.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) struct Tuned {
    weight: u16,
    bold: bool,
    axes: Axes,
    /// How much bigger it's drawn, as its bits.
    scale: u32,
    palette: Option<Arc<FontPalette>>,
}

/// What an instance is made of, past its face and weight.
#[derive(Clone, Copy)]
pub(crate) struct Making<'a> {
    /// Where its axes are.
    pub axes: &'a [([u8; 4], f32)],
    /// Whether its letters are thickened.
    pub bold: bool,
    /// How big it is, 1 as its file has it.
    pub scale: f32,
    /// The colors of its color glyphs, if not its own.
    pub palette: Option<&'a Arc<FontPalette>>,
}

/// The face text asks a family for.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Wanted {
    pub weight: u16,
    pub style: FontStyle,
    /// In percent of a normal font's.
    pub width: f32,
    /// Whether italic text passes over faces that only lean (`font-synthesis-style: oblique-only`).
    pub true_italic: bool,
}

impl Wanted {
    pub(crate) const REGULAR: Wanted = Wanted {
        weight: 400,
        style: FontStyle::Normal,
        width: 100.0,
        true_italic: false,
    };

    /// What text of `style` asks for.
    pub(super) fn by(style: &ComputedStyle) -> Wanted {
        Wanted {
            weight: style.font_weight,
            style: style.font_style,
            width: style.font_details().width,
            true_italic: style.font_details().synthesis.style == StyleSynthesis::ObliqueOnly,
        }
    }
}

/// What a face is picked for.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Fits {
    weights: (u16, u16),
    /// In percent (CSS `font-width`).
    widths: (f32, f32),
    style: FaceStyle,
}

/// What a face has past its [`FaceInfo`].
#[derive(Clone)]
pub(crate) struct FaceReach {
    pub fits: Fits,
    /// The widths its axis is kept to, if they're less than all of it.
    widths: Option<(f32, f32)>,
    /// Whether it has bold letters, or its rule says so.
    bold: bool,
    /// A variable font's axes; none for a static one.
    pub axes: Arc<[Axis]>,
    /// Where its axes are unless text says otherwise (`@font-face`'s `font-variation-settings`).
    pub variations: FontVariations,
    /// Its features unless text says otherwise (`@font-face`'s `font-feature-settings`).
    pub features: FontFeatureSettings,
    /// Its features unless text says otherwise are for this language system (`@font-face`'s `font-language-override`).
    pub language: Option<[u8; 4]>,
    /// Whether it joins letters by itself (`liga` and `clig`).
    pub ligates: bool,
    /// The kinds of capitals it has, each by its bit in [`CAPITALS`].
    pub capitals: u8,
    /// How big it's drawn, and its lines' height (`size-adjust` and the metric overrides).
    pub metrics: FaceMetrics,
}

impl FaceReach {
    /// What the face `index` of the font file `data` says of itself, `info` with it.
    pub(crate) fn of(data: &[u8], index: u32, info: &FaceInfo) -> FaceReach {
        let (width, axes) = system::width_and_axes(data, index).unwrap_or((100.0, Vec::new()));
        let own = axes
            .iter()
            .find(|a| &a.tag == b"wdth")
            .map_or((width, width), |a| (a.min, a.max));
        let weights = info.variable_weight.unwrap_or((info.weight, info.weight));
        let (ligates, capitals) = substitutions(data, index);
        FaceReach {
            fits: Fits {
                weights,
                widths: own,
                style: if info.italic {
                    FaceStyle::Italic
                } else {
                    FaceStyle::Auto
                },
            },
            widths: None,
            bold: weights.1 >= BOLD || info.variable_weight.is_some(),
            axes: axes.into(),
            variations: Arc::from([]),
            features: None,
            language: None,
            ligates,
            capitals,
            metrics: FaceMetrics::default(),
        }
    }

    /// The font file `data` as `rule` has it: what `auto` leaves out is picked as a regular face's is, and drawn as far
    /// as the font goes.
    pub(crate) fn ruled(data: &[u8], rule: &FontFaceRule) -> (FaceInfo, FaceReach) {
        let own = describe_font(data).unwrap_or_default();
        let weights = rule.weight.unwrap_or((400, 400));
        let reach = own.variable_weight.map(|(min, max)| match rule.weight {
            Some((lo, hi)) => (lo.clamp(min, max), hi.clamp(min, max)),
            None => (min, max),
        });
        let info = FaceInfo {
            weight: weights.0,
            italic: matches!(rule.style, FaceStyle::Italic | FaceStyle::Oblique(..)),
            variable_weight: reach,
        };
        let face = FaceReach {
            fits: Fits {
                weights,
                widths: rule.width.unwrap_or((100.0, 100.0)),
                style: rule.style,
            },
            widths: rule.width,
            // A variable font whose rule leaves the weight to it has the weights it has.
            bold: weights.1 >= BOLD || reach.map_or(own.weight >= BOLD, |r| r.1 >= BOLD || rule.weight.is_none()),
            variations: rule.variations.clone(),
            features: rule.features.clone(),
            language: rule.language,
            metrics: rule.metrics,
            ..FaceReach::of(data, 0, &own)
        };
        (info, face)
    }

    /// Whether text of `style` leans in it by itself.
    pub(crate) fn leans(&self) -> bool {
        match self.fits.style {
            FaceStyle::Normal => false,
            FaceStyle::Auto => self.has(b"slnt") || self.has(b"ital"),
            FaceStyle::Italic | FaceStyle::Oblique(..) => true,
        }
    }

    fn has(&self, tag: &[u8; 4]) -> bool {
        self.axes.iter().any(|a| &a.tag == tag)
    }

    /// The axes that lean text of `style`, and where each is put; one the font hasn't is left out later. `slnt` is in
    /// degrees the other way from CSS's.
    fn slant(&self, style: FontStyle) -> Option<[([u8; 4], f32); 2]> {
        let angle = match style {
            FontStyle::Normal => 0.0,
            FontStyle::Italic => FontStyle::OBLIQUE,
            FontStyle::Oblique(angle) => angle,
        };
        let angle = match self.fits.style {
            FaceStyle::Normal => return None,
            FaceStyle::Oblique(lo, hi) => angle.clamp(lo, hi),
            FaceStyle::Auto | FaceStyle::Italic => angle,
        };
        let cursive = [(*b"ital", 1.0), (*b"slnt", 0.0)];
        let leaning = [(*b"ital", 0.0), (*b"slnt", 0.0 - angle)];
        // By the axis meant for it, or else by the other.
        match (self.fits.style, style) {
            (FaceStyle::Auto, FontStyle::Normal) => None,
            (FaceStyle::Oblique(..), FontStyle::Normal) => Some(leaning),
            (FaceStyle::Oblique(..), _) | (_, FontStyle::Oblique(_)) => {
                Some(if self.has(b"slnt") { leaning } else { cursive })
            }
            (_, FontStyle::Normal) => Some(cursive),
            (_, FontStyle::Italic) => Some(if self.has(b"ital") { cursive } else { leaning }),
        }
    }

    /// The axis `tag` within its reach at `value`, if the face has it.
    fn at(&self, tag: [u8; 4], value: f32) -> Option<f32> {
        let axis = self.axes.iter().find(|a| a.tag == tag)?;
        Some(value.clamp(axis.min, axis.max.max(axis.min)))
    }
}

/// The features that turn letters into capitals of a kind.
pub(crate) const CAPITALS: [[u8; 4]; 6] = [*b"smcp", *b"c2sc", *b"pcap", *b"c2pc", *b"unic", *b"titl"];

/// Whether the font has ligatures that are on unless they're turned off, and which of [`CAPITALS`] it has, for any
/// script.
fn substitutions(data: &[u8], index: u32) -> (bool, u8) {
    let (mut ligates, mut capitals) = (false, 0);
    if let Ok(font) = Font::from_bytes(data, index, FontScaling::EmNormalized)
        && let Some(features) = font.face().tables().gsub.map(|t| t.features)
    {
        for f in features {
            let tag = f.tag.to_bytes();
            ligates |= matches!(&tag, b"liga" | b"clig");
            if let Some(k) = CAPITALS.iter().position(|t| *t == tag) {
                capitals |= 1 << k;
            }
        }
    }
    (ligates, capitals)
}

/// How far the weights `lo` to `hi` are from `asked`, as CSS Fonts orders them: a face with a smaller one is nearer.
/// From 400 to 500, heavier up to 500 comes first, then lighter, then heavier still; lighter text looks for lighter
/// faces first, and bolder text for bolder.
pub(crate) fn weight_order(asked: u16, (lo, hi): (u16, u16)) -> u32 {
    let (above, below) = (u32::from(lo.saturating_sub(asked)), u32::from(asked.saturating_sub(hi)));
    let side = match asked {
        _ if above + below == 0 => return 0,
        _ if below > 0 => u32::from(asked >= 400),
        0..400 => 1,
        400..=500 if lo > 500 => 2,
        _ => 0,
    };
    side * 1000 + above + below
}

/// How far the widths `lo` to `hi` are from `asked`, as CSS Fonts orders them: narrower ones first for normal and
/// narrow text, wider ones first for wide.
fn width_order(asked: f32, (lo, hi): (f32, f32)) -> u32 {
    let (above, below) = ((lo - asked).max(0.0), (asked - hi).max(0.0));
    if above == 0.0 && below == 0.0 {
        return 0;
    }
    let second = (above > 0.0) == (asked <= 100.0);
    // Widths are kept to a hundredth of a percent, and none is past a few hundred.
    u32::from(second) * 1_000_000 + ((above + below) * 100.0).min(900_000.0) as u32 + 1
}

/// How far a face of style `has` is from `asked`, as CSS Fonts orders them.
fn style_order(wanted: Wanted, has: FaceStyle) -> u8 {
    let covers = |angle: f32| matches!(has, FaceStyle::Oblique(lo, hi) if (lo..=hi).contains(&angle));
    let oblique = matches!(has, FaceStyle::Oblique(..));
    match wanted.style {
        FontStyle::Normal => match has {
            FaceStyle::Auto | FaceStyle::Normal => 0,
            _ if covers(0.0) => 0,
            FaceStyle::Oblique(..) => 1,
            FaceStyle::Italic => 2,
        },
        FontStyle::Italic => match has {
            FaceStyle::Italic => 0,
            _ if oblique => 1 + 2 * u8::from(wanted.true_italic),
            _ => 2,
        },
        FontStyle::Oblique(angle) => match has {
            _ if covers(angle) => 0,
            FaceStyle::Oblique(..) => 1,
            // Slanted if it may be: italics are letters of another shape, which `oblique` doesn't ask for.
            FaceStyle::Auto | FaceStyle::Normal => 2,
            FaceStyle::Italic => 3,
        },
    }
}

/// Where a face stands among a family's for the one `wanted`: the least is the one to draw in. CSS looks at width first,
/// then style, then weight.
pub(super) fn face_order(face: &Face, wanted: Wanted) -> (u32, u8, u32) {
    let fits = &face.reach.fits;
    (
        width_order(wanted.width, fits.widths),
        style_order(wanted, fits.style),
        weight_order(wanted.weight, fits.weights),
    )
}

impl TextEngine {
    /// The font text of `style` is drawn in: [`TextEngine::choose`] with everything CSS has to say of it, the width, the
    /// axes of a variable font and what may be synthesized.
    pub fn choose_for(&mut self, style: &ComputedStyle) -> FontChoice {
        self.choose_as(
            &style.font_family,
            Wanted::by(style),
            style.font_details.as_ref(),
            Some(style.font_size),
        )
    }

    /// The instance of `face` for the one `wanted` and text of `details` and `size` (unknown when `None`), and whether it
    /// depends on the size.
    pub(super) fn tuned(
        &mut self,
        face: usize,
        wanted: Wanted,
        details: &FontDetails,
        size: Option<f32>,
    ) -> (FontId, bool) {
        let mut scale = self.faces[face].reach.metrics.size;
        // In place of the size its rule gives it.
        if let Some(FontSizeAdjust {
            metric,
            value: Some(value),
        }) = details.size_adjust
        {
            let (plain, _) = self.tuned_at(face, wanted, details, size, 1.0);
            let has = metric.of(&self.units_of(plain));
            scale = if has > 0.0 { value / has } else { 1.0 };
        }
        let scale = scale.min(MOST);
        self.tuned_at(face, wanted, details, size.map(|s| s * scale), scale)
    }

    /// [`TextEngine::tuned`] drawn `scale` as big, for text that comes out at `size`.
    fn tuned_at(
        &mut self,
        face: usize,
        wanted: Wanted,
        details: &FontDetails,
        size: Option<f32>,
        scale: f32,
    ) -> (FontId, bool) {
        let f = &self.faces[face];
        let w = &f.reach;
        let weight = match f.info.variable_weight {
            Some((lo, hi)) => wanted.weight.clamp(lo, hi),
            None => f.info.weight,
        };
        let bold = wanted.weight >= BOLD && !w.bold && details.synthesis.weight && !glyphs::has_color(&f.data, f.index);
        let palette = self.palette_of(face, details);
        let as_is = !bold && scale == 1.0 && palette.is_none();
        if as_is && w.axes.iter().all(|a| &a.tag == b"wght") && details.variations.is_empty() && w.variations.is_empty()
        {
            return (self.instance(face, weight), false);
        }
        let mut axes: Vec<([u8; 4], f32)> = Vec::new();
        let mut set = |tag: [u8; 4], value: f32| {
            if let Some(value) = w.at(tag, value) {
                axes.retain(|(t, _)| *t != tag);
                axes.push((tag, value));
            }
        };
        // Each over the ones before it, as CSS Fonts 4 orders them.
        if f.info.variable_weight.is_some() {
            set(*b"wght", f32::from(weight));
        }
        set(
            *b"wdth",
            w.widths.map_or(wanted.width, |(lo, hi)| wanted.width.clamp(lo, hi)),
        );
        for (tag, value) in w.slant(wanted.style).into_iter().flatten() {
            set(tag, value);
        }
        // Installed fonts are drawn for one size: see `OPTICAL_SIZE`.
        let sized = !f.system && details.optical_sizing && w.has(b"opsz");
        if f.system {
            set(*b"opsz", fonts::OPTICAL_SIZE);
        } else if sized && let Some(size) = size {
            // Whole pixels, so that text growing or shrinking doesn't have a font of its own for each frame.
            set(*b"opsz", size.round());
        }
        for &(tag, value) in w.variations.iter().chain(details.variations.iter()) {
            set(tag, value);
        }
        // An axis where the font has it anyway needs no instance of its own.
        axes.retain(|(tag, v)| {
            tag == b"wght" || f.system && tag == b"opsz" || w.axes.iter().any(|a| a.tag == *tag && a.default != *v)
        });
        axes.sort_unstable_by_key(|a| a.0);
        let optical = f.system.then(|| w.at(*b"opsz", fonts::OPTICAL_SIZE)).flatten();
        let plain = |&(tag, v): &([u8; 4], f32)| match &tag {
            b"wght" => v == f32::from(weight),
            b"opsz" => Some(v) == optical,
            _ => false,
        };
        if as_is && axes.iter().all(plain) {
            return (self.instance(face, weight), sized);
        }
        let key = Tuned {
            weight,
            bold,
            axes: axes.iter().map(|&(tag, v)| (tag, v.to_bits())).collect(),
            scale: scale.to_bits(),
            palette: palette.clone(),
        };
        if let Some(&id) = self.tuned.get(&(face, key.clone())) {
            return (id, sized);
        }
        let making = Making {
            axes: &axes,
            bold,
            scale,
            palette: palette.as_ref(),
        };
        let id = self.make_instance(face, weight, making);
        self.tuned.insert((face, key), id);
        if scale != 1.0 && scale > 0.0 {
            let (as_is, _) = self.tuned_at(face, wanted, details, size, 1.0);
            self.drawn.insert(id, (as_is, scale));
        }
        (id, sized)
    }

    /// The font whose glyphs text laid out in `font` is drawn with, and how much bigger than the text's size: `font`
    /// itself, or for one that `size-adjust` or `font-size-adjust` scales the same font unscaled. So what's drawn says
    /// how big its letters are, which renderers go by, and letters adjusted to many sizes are kept once.
    #[doc(hidden)]
    pub fn drawn(&self, font: FontId) -> (FontId, f32) {
        self.drawn.get(&font).copied().unwrap_or((font, 1.0))
    }
}

/// `contours`, of a font drawn `scale` as big, with every stroke [`THICKER`]: each point moved out from the ink by half of that, as FreeType makes bold
/// letters. Sharp corners and short edges move less, so that none turns inside out.
pub(super) fn embolden(contours: &mut [Vec<OutlineSegment>], scale: f32) {
    let points = |c: &[OutlineSegment]| -> Vec<[f32; 2]> {
        c.iter()
            .flat_map(|s| match s {
                OutlineSegment::Line(p) => &p[..1],
                OutlineSegment::Quad(p) => &p[..2],
                OutlineSegment::Cubic(p) => &p[..3],
            })
            .copied()
            .collect()
    };
    let area = |p: &[[f32; 2]]| -> f32 {
        (0..p.len())
            .map(|i| {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                a[0] * b[1] - b[0] * a[1]
            })
            .sum()
    };
    let all: Vec<_> = contours.iter().map(|c| points(c)).collect();
    // The outsides of a glyph go around one way and its holes the other: more of it is outside.
    let way = if all.iter().map(|p| area(p)).sum::<f32>() < 0.0 {
        -1.0
    } else {
        1.0
    };
    for (contour, points) in contours.iter_mut().zip(all) {
        let n = points.len();
        // The direction from one point to another, and how far that is, unless they're at the same place.
        let toward = |from: [f32; 2], to: [f32; 2]| -> Option<([f32; 2], f32)> {
            let d = [to[0] - from[0], to[1] - from[1]];
            let len = d[0].hypot(d[1]);
            (len > 1e-6).then(|| ([d[0] / len, d[1] / len], len))
        };
        // The places the contour goes through, each once for the points in a row that are there, and which each point is
        // at: points in one place move together.
        let mut places: Vec<[f32; 2]> = Vec::with_capacity(n);
        let mut at: Vec<usize> = Vec::with_capacity(n);
        for &p in &points {
            if places.last().is_none_or(|&last| toward(last, p).is_some()) {
                places.push(p);
            }
            at.push(places.len() - 1);
        }
        while places.len() > 1 && toward(places[places.len() - 1], places[0]).is_none() {
            places.pop();
        }
        let count = places.len();
        let shifts: Vec<[f32; 2]> = (0..count)
            .map(|i| {
                let (p, still) = (places[i], [0.0; 2]);
                let (last, next) = (places[(i + count - 1) % count], places[(i + 1) % count]);
                let (Some((back, before)), Some((out, after))) = (toward(p, last), toward(p, next)) else {
                    return still;
                };
                let into = [-back[0], -back[1]];
                let straight = into[0] * out[0] + into[1] * out[1];
                if straight < -0.9375 {
                    return still;
                }
                let turn = way * (out[0] * into[1] - out[1] * into[0]);
                // Along both edges' outsides, as far as brings each edge out by the same.
                let side = [way * (into[1] + out[1]), -way * (into[0] + out[0])];
                let (by, room) = (0.5 * THICKER * scale, before.min(after));
                let far = if by * turn <= room * (1.0 + straight) {
                    by / (1.0 + straight)
                } else {
                    room / turn
                };
                [side[0] * far, side[1] * far]
            })
            .collect();
        let moved: Vec<[f32; 2]> = (points.iter().zip(at))
            .map(|(p, at)| {
                // Those at the end of the contour that are where it starts.
                let by = shifts[if at < count { at } else { 0 }];
                [p[0] + by[0], p[1] + by[1]]
            })
            .collect();
        let mut at = 0;
        for s in contour {
            let p = |k: usize| moved[(at + k) % n];
            at += match s {
                OutlineSegment::Line(l) => {
                    *l = [p(0), p(1)];
                    1
                }
                OutlineSegment::Quad(q) => {
                    *q = [p(0), p(1), p(2)];
                    2
                }
                OutlineSegment::Cubic(c) => {
                    *c = [p(0), p(1), p(2), p(3)];
                    3
                }
            };
        }
    }
}
