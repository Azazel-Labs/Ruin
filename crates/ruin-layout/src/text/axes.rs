//! What a face's file has beyond its weight and slant: a variable font's axes and the points of them it names, how
//! wide it is, its features and its palettes; and the point of its axes a style asks for.

use super::*;
use crate::style::computed::{FontControls, FontPalette, FontStyle, PaletteBase, SynthesisStyle};
use smallvec::SmallVec;

/// An axis's or feature's four characters.
pub(crate) type Tag = [u8; 4];

/// One of a variable font's axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Axis {
    pub tag: Tag,
    pub min: f32,
    pub default: f32,
    pub max: f32,
}

/// A palette of a color font: whether it's for light or dark backgrounds, or both, as far as the font says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PaletteFor {
    pub light: bool,
    pub dark: bool,
}

/// What a face's file has, read once when it's added.
#[derive(Clone, Debug, Default)]
pub(crate) struct Traits {
    pub axes: Box<[Axis]>,
    /// The points of its axes it names, each with a value for every axis, in order.
    pub named: Box<[(String, Box<[f32]>)]>,
    /// How wide it's drawn, in percent of a normal width, where it has no axis for it.
    pub width: f32,
    /// Its substitution features, sorted.
    pub features: Box<[Tag]>,
    /// The language systems its substitutions and positions have, in any script, sorted.
    pub languages: Box<[Tag]>,
    pub palettes: Box<[PaletteFor]>,
}

/// What a style asks of a font beyond its family.
#[derive(Clone, Copy, Debug)]
pub struct FontAsk<'a> {
    pub weight: u16,
    pub style: FontStyle,
    /// The size it's shown at in pixels, which a font with an axis for it is drawn for; `None` to leave that to the
    /// font.
    pub size: Option<f32>,
    pub controls: &'a FontControls,
}

impl<'a> FontAsk<'a> {
    /// What `style` asks.
    pub fn of(style: &'a crate::style::ComputedStyle) -> FontAsk<'a> {
        FontAsk {
            weight: style.font_weight,
            style: style.font_style,
            size: Some(style.font_size),
            controls: style.font_controls(),
        }
    }

    pub(crate) fn plain(weight: u16, italic: bool) -> FontAsk<'static> {
        FontAsk {
            weight,
            style: if italic { FontStyle::Italic } else { FontStyle::Normal },
            size: None,
            controls: FontControls::initial(),
        }
    }

    pub(crate) fn want(&self) -> Want {
        Want {
            weight: self.weight,
            // An upright face is nearer to a slight lean than an italic is.
            italic: match self.style {
                FontStyle::Oblique(d) => d.unsigned_abs() >= 11,
                style => style.leans(),
            },
            width: self.controls.width,
        }
    }
}

/// What a family's faces are matched by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Want {
    pub weight: u16,
    pub italic: bool,
    pub width: f32,
}

impl Want {
    pub fn plain(weight: u16, italic: bool) -> Want {
        Want {
            weight,
            italic,
            width: 100.0,
        }
    }

    /// How far a face is from it, the least the nearest: by width, then style, then weight, as CSS Fonts has it.
    pub(super) fn distance(&self, face: &Face) -> (u32, bool, u32) {
        let (lo, hi) = face.widths();
        let width = if (lo..=hi).contains(&self.width) {
            0.0
        } else if self.width <= 100.0 {
            // Narrower ones first, then wider.
            if hi < self.width {
                self.width - hi
            } else {
                1000.0 + lo - self.width
            }
        } else if lo > self.width {
            lo - self.width
        } else {
            1000.0 + self.width - hi
        };
        let style = face.info.italic != self.italic && !face.leans_any_way();
        let (lo, hi) = face
            .info
            .variable_weight
            .unwrap_or((face.info.weight, face.info.weight));
        let (w, lo, hi) = (u32::from(self.weight), u32::from(lo), u32::from(hi));
        let weight = if (lo..=hi).contains(&w) {
            0
        } else if (400..=500).contains(&w) && lo > w && lo <= 500 {
            lo - w
        } else if w <= 500 {
            // Lighter ones first, then bolder.
            if hi < w { 1000 + w - hi } else { 2000 + lo - w }
        } else if lo > w {
            lo - w
        } else {
            1000 + w - hi
        };
        ((width * 100.0) as u32, style, weight)
    }
}

/// Colors in the place of a palette's, by their index in it, sRGB.
pub(crate) type Recolored = Arc<[(u16, [u8; 4])]>;

/// How an instance of a face is drawn beyond its weight. The default is a face as a style that asks for nothing of the
/// kind has it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct Look {
    /// The axes set, sorted, and their values' bits; an axis at its default is left out.
    pub axes: Box<[(Tag, u32)]>,
    /// How far its outlines are pushed out for a bold it lacks, in 1024ths of an em.
    pub bolder: u8,
    /// Which palette its color glyphs are painted from.
    pub palette: u16,
    /// Colors put in the place of that palette's, sRGB.
    pub colors: Option<Recolored>,
}

impl Look {
    pub fn axes(&self) -> impl Iterator<Item = (Tag, f32)> + '_ {
        self.axes.iter().map(|&(tag, v)| (tag, f32::from_bits(v)))
    }
}

/// The lightest weight that's a bold, which a face lighter than it is thickened for.
pub(crate) const BOLD: u16 = 600;

/// How far a glyph's outline is pushed out for a bold its family lacks, in 1024ths of an em: as Chrome has it, a 64th
/// at 36 pixels and over and more at small sizes (a 48th at 9), in steps, so sizes near each other share their glyphs.
pub(crate) fn bolder(size: f32) -> u8 {
    match size {
        s if s >= 30.0 => 16,
        s if s >= 20.0 => 18,
        s if s >= 12.0 => 20,
        _ => 21,
    }
}

/// The least size thickened as `size` is.
pub(crate) fn bolder_from(size: f32) -> f32 {
    [30.0, 20.0, 12.0].into_iter().find(|&s| size >= s).unwrap_or(1.0)
}

impl Face {
    /// The widths it's for, in percent.
    fn widths(&self) -> (f32, f32) {
        match (self.settings.width, self.traits.axis(b"wdth")) {
            (Some(w), _) => w,
            (None, Some(a)) => (a.min, a.max),
            (None, None) => (self.traits.width, self.traits.width),
        }
    }

    /// Whether an axis of it leans its letters, so it's for upright and italic text alike.
    fn leans_any_way(&self) -> bool {
        self.settings.slant.is_none_or(|(a, b)| a != b)
            && !self.info.italic
            && (self.traits.axis(b"slnt").is_some() || self.traits.axis(b"ital").is_some_and(|a| a.max >= 1.0))
    }

    /// Whether it and `other` are of one weight, width and style, so each may draw some of a run's characters.
    pub fn alike(&self, other: &Face) -> bool {
        self.system == other.system
            && self.info == other.info
            && self.widths() == other.widths()
            && self.settings.slant == other.settings.slant
            && self.family == other.family
    }

    /// The instance of it `ask` asks for: its weight, how it's drawn besides, and whether glyphs are slanted for an
    /// italic it lacks.
    pub fn look(&self, ask: &FontAsk<'_>) -> (u16, Look, bool) {
        let c = ask.controls;
        let weight = match self.info.variable_weight {
            Some((lo, hi)) => ask.weight.clamp(lo, hi),
            None => self.info.weight,
        };
        let traits = &self.traits;
        let mut look = Look::default();
        let leans = ask.style.leans();
        let mut leaned = self.info.italic;
        if !traits.axes.is_empty() {
            let mut at: SmallVec<[(Tag, f32); 8]> = SmallVec::new();
            // In CSS's order, the later over the earlier: what the style's own properties ask, the face's settings,
            // the size, then the style's settings.
            if let Some(a) = traits.axis(b"wdth") {
                let (lo, hi) = self.widths();
                at.push((a.tag, ask.controls.width.clamp(lo, hi.max(lo))));
            }
            if leans {
                // `slnt` counts to the left.
                if let Some(a) = traits.axis(b"slnt") {
                    let (lo, hi) = self.settings.slant.unwrap_or((-a.max, -a.min));
                    let angle = match ask.style {
                        FontStyle::Oblique(d) => f32::from(d),
                        _ => 14.0,
                    };
                    let angle = angle.clamp(lo, hi.max(lo));
                    at.push((a.tag, -angle));
                    leaned |= angle != 0.0;
                } else if let Some(a) = traits.axis(b"ital").filter(|a| a.max >= 1.0 && !self.info.italic) {
                    at.push((a.tag, 1.0));
                    leaned = true;
                }
            }
            if let Some(name) = &self.settings.named_instance
                && let Some((_, values)) = traits.named.iter().find(|(n, _)| n.eq_ignore_ascii_case(name))
            {
                at.extend(traits.axes.iter().zip(values).map(|(a, &v)| (a.tag, v)));
            }
            at.extend(self.settings.variations.iter().flat_map(|v| v.iter().copied()));
            if let Some(a) = traits.axis(b"opsz") {
                // To whole pixels, so a size that animates makes a few instances and not one a frame.
                let scale = self.settings.size_adjust.unwrap_or(1.0);
                let size = ask.size.filter(|_| c.optical_sizing).map(|s| (s * scale).round());
                let set = at.iter().any(|(t, _)| t == b"opsz");
                match size {
                    Some(v) => at.push((a.tag, v)),
                    None if self.system && !set => at.push((
                        a.tag,
                        if c.optical_sizing {
                            fonts::OPTICAL_SIZE
                        } else {
                            a.default
                        },
                    )),
                    None => {}
                }
            }
            at.extend(c.variations.iter().flat_map(|v| v.iter().copied()));
            let mut axes: Vec<(Tag, u32)> = Vec::new();
            for a in &traits.axes {
                let Some(&(_, v)) = at.iter().rev().find(|(t, _)| *t == a.tag) else {
                    continue;
                };
                let v = v.clamp(a.min, a.max.max(a.min));
                // The weight's is the instance's own, unless a setting says otherwise.
                let same = if a.tag == *b"wght" && self.info.variable_weight.is_some() {
                    f32::from(weight)
                } else {
                    a.default
                };
                if v != same {
                    axes.push((a.tag, v.to_bits()));
                }
            }
            axes.sort_unstable();
            look.axes = axes.into();
        }
        let slanted = leans
            && !leaned
            && match (c.synthesis_style, ask.style) {
                (SynthesisStyle::None, _) => false,
                // The made-up slant is of one angle, for those as steep or more, as in Chrome.
                (_, FontStyle::Oblique(d)) => d >= 14,
                (s, _) => s == SynthesisStyle::Auto,
            };
        if ask.weight >= BOLD && weight < BOLD && c.synthesis_weight && self.thickens() {
            look.bolder = bolder(ask.size.unwrap_or(16.0));
        }
        if !traits.palettes.is_empty() {
            (look.palette, look.colors) = self.palette(&c.palette);
        }
        (weight, look, slanted)
    }

    /// Which of its palettes `palette` is, and the colors changed in it.
    pub(super) fn palette(&self, palette: &FontPalette) -> (u16, Option<Recolored>) {
        let all = &self.traits.palettes;
        let first = |of: fn(&PaletteFor) -> bool| all.iter().position(of).unwrap_or(0) as u16;
        match palette {
            FontPalette::Normal => (0, None),
            FontPalette::Light => (first(|p| p.light), None),
            FontPalette::Dark => (first(|p| p.dark), None),
            FontPalette::Named(_, rules) => {
                let ours = |f: &Arc<str>| f.trim().eq_ignore_ascii_case(&self.family);
                let Some(rule) = rules.iter().rev().find(|r| r.families.iter().any(ours)) else {
                    return (0, None);
                };
                let base = match rule.base {
                    PaletteBase::Index(i) if usize::from(i) < all.len() => i,
                    PaletteBase::Index(_) => 0,
                    PaletteBase::Light => first(|p| p.light),
                    PaletteBase::Dark => first(|p| p.dark),
                };
                (base, (!rule.colors.is_empty()).then(|| rule.colors.clone()))
            }
        }
    }

    /// Whether glyphs are thickened for a bold it lacks: not a character grid's, whose cells are whole.
    fn thickens(&self) -> bool {
        self.family != cells::FAMILY
    }
}

impl Traits {
    pub fn axis(&self, tag: &Tag) -> Option<&Axis> {
        self.axes.iter().find(|a| a.tag == *tag)
    }

    /// Whether it has substitution feature `tag`, for any script.
    pub fn has_feature(&self, tag: &Tag) -> bool {
        self.features.binary_search(tag).is_ok()
    }

    /// What face `index` of the font file `data` has, read once for each file however many engines have it.
    pub fn of(data: &Arc<Vec<u8>>, index: u32) -> Arc<Traits> {
        type Read = (std::sync::Weak<Vec<u8>>, u32, Arc<Traits>);
        static READ: std::sync::Mutex<Vec<Read>> = std::sync::Mutex::new(Vec::new());
        let mut read = READ.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((.., traits)) = read
            .iter()
            .find(|(d, i, _)| *i == index && std::ptr::eq(d.as_ptr(), Arc::as_ptr(data)))
        {
            return traits.clone();
        }
        read.retain(|(d, ..)| d.strong_count() > 0);
        let traits = Arc::new(Traits::read(data, index));
        read.push((Arc::downgrade(data), index, traits.clone()));
        traits
    }

    /// What face `index` of the font file `data` has.
    fn read(data: &[u8], index: u32) -> Traits {
        let (axes, named) = table(data, index, b"fvar")
            .and_then(|t| variations(t, table(data, index, b"name").unwrap_or_default()))
            .unwrap_or_default();
        let class = table(data, index, b"OS/2").and_then(|t| u16_at(t, 6)).unwrap_or(5);
        const WIDTHS: [f32; 9] = [50.0, 62.5, 75.0, 87.5, 100.0, 112.5, 125.0, 150.0, 200.0];
        Traits {
            axes,
            named,
            width: WIDTHS[usize::from(class.clamp(1, 9)) - 1],
            features: table(data, index, b"GSUB").and_then(features).unwrap_or_default(),
            languages: {
                let of = |tag| table(data, index, tag).and_then(languages).unwrap_or_default();
                let mut tags = of(b"GSUB");
                tags.extend(of(b"GPOS"));
                tags.sort_unstable();
                tags.dedup();
                tags.into()
            },
            palettes: table(data, index, b"CPAL").and_then(palettes).unwrap_or_default(),
        }
    }
}

/// How many bytes in the file face `index`'s table directory starts.
fn directory(data: &[u8], index: u32) -> Option<usize> {
    if data.get(..4)? == b"ttcf" {
        Some(u32_at(data, 12 + 4 * index as usize)? as usize)
    } else {
        Some(0)
    }
}

/// Where table `tag` of face `index` is in the font file `data`.
pub(crate) fn table_range(data: &[u8], index: u32, tag: &Tag) -> Option<Range<usize>> {
    let at = directory(data, index)?;
    let count = usize::from(u16_at(data, at + 4)?);
    let r = (0..count)
        .map(|i| at + 12 + i * 16)
        .find(|&r| data.get(r..r + 4) == Some(tag))?;
    let start = u32_at(data, r + 8)? as usize;
    let end = start.checked_add(u32_at(data, r + 12)? as usize)?;
    (end <= data.len()).then_some(start..end)
}

fn table<'a>(data: &'a [u8], index: u32, tag: &Tag) -> Option<&'a [u8]> {
    data.get(table_range(data, index, tag)?)
}

fn u16_at(b: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_be_bytes(b.get(i..i + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

fn fixed_at(b: &[u8], i: usize) -> Option<f32> {
    Some(u32_at(b, i)? as i32 as f32 / 65536.0)
}

type Named = Box<[(String, Box<[f32]>)]>;

/// An `fvar` table's axes, and the points it names, by their names in the `name` table.
fn variations(fvar: &[u8], name: &[u8]) -> Option<(Box<[Axis]>, Named)> {
    let start = usize::from(u16_at(fvar, 4)?);
    let count = usize::from(u16_at(fvar, 8)?);
    let size = usize::from(u16_at(fvar, 10)?);
    let axes: Box<[Axis]> = (0..count)
        .map(|i| {
            let at = start + i * size;
            Some(Axis {
                tag: fvar.get(at..at + 4)?.try_into().ok()?,
                min: fixed_at(fvar, at + 4)?,
                default: fixed_at(fvar, at + 8)?,
                max: fixed_at(fvar, at + 12)?,
            })
        })
        .collect::<Option<_>>()?;
    let instances = usize::from(u16_at(fvar, 12)?);
    let instance_size = usize::from(u16_at(fvar, 14)?);
    let first = start + count * size;
    let named = (0..instances)
        .filter_map(|i| {
            let at = first + i * instance_size;
            let id = u16_at(fvar, at)?;
            let values = (0..count)
                .map(|k| fixed_at(fvar, at + 4 + 4 * k))
                .collect::<Option<Box<[f32]>>>()?;
            Some((system::name(name, id)?, values))
        })
        .collect();
    Some((axes, named))
}

/// The tags of a `GSUB` table's features, sorted.
fn features(gsub: &[u8]) -> Option<Box<[Tag]>> {
    let list = usize::from(u16_at(gsub, 6)?);
    let count = usize::from(u16_at(gsub, list)?);
    let mut tags: Vec<Tag> = (0..count)
        .filter_map(|i| {
            let at = list + 2 + i * 6;
            gsub.get(at..at + 4)?.try_into().ok()
        })
        .collect();
    tags.sort_unstable();
    tags.dedup();
    Some(tags.into())
}

/// The language systems of a `GSUB` or `GPOS` table's scripts.
fn languages(layout: &[u8]) -> Option<Vec<Tag>> {
    let list = usize::from(u16_at(layout, 4)?);
    let scripts = usize::from(u16_at(layout, list)?);
    let mut tags = Vec::new();
    for k in 0..scripts {
        let script = list + usize::from(u16_at(layout, list + 2 + k * 6 + 4)?);
        let count = usize::from(u16_at(layout, script + 2)?);
        for i in 0..count {
            let at = script + 4 + i * 6;
            tags.push(layout.get(at..at + 4)?.try_into().ok()?);
        }
    }
    Some(tags)
}

/// What each of a `CPAL` table's palettes is for.
fn palettes(cpal: &[u8]) -> Option<Box<[PaletteFor]>> {
    let count = usize::from(u16_at(cpal, 4)?);
    // Version 1 has an array of types after the palettes' first records.
    let types = (u16_at(cpal, 0)? >= 1)
        .then(|| u32_at(cpal, 12 + 2 * count))
        .flatten()
        .filter(|&at| at != 0);
    Some(
        (0..count)
            .map(|i| {
                let t = types.and_then(|at| u32_at(cpal, at as usize + 4 * i)).unwrap_or(0);
                PaletteFor {
                    light: t & 1 != 0,
                    dark: t & 2 != 0,
                }
            })
            .collect(),
    )
}
