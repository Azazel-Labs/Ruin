//! What a font says of setting math: its OpenType `MATH` table (constants, glyphs' italic corrections and accent
//! attachments, and how glyphs stretch), and stretched glyphs as paragraphs of their own.
//!
//! The table is read where it lies in the font's bytes, a value at a time: a formula asks little of it. Lengths
//! come out in em. A font without one gets the fallbacks MathML Core suggests, from its other tables.

use super::*;

/// The built-in math font: STIX Two Math, under the SIL Open Font License (`crates/ruin/fonts/STIXTwoMath-OFL.txt`).
const STIX: &[u8] = include_bytes!("../../../ruin/fonts/STIXTwoMath.woff2");

/// The family name CSS gives a math font, which the built-in one answers to unless the host adds its own.
pub(crate) const MATH_FAMILY: &str = "math";

/// The most glyphs an assembly is made of: a taller bracket than any page has, and a bound on a hostile font.
const MOST_PARTS: usize = 4096;

/// A font's math constants (see the `MathConstants` table), in em but for the factors.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MathConstants {
    pub display_operator_min_height: f32,
    pub axis_height: f32,
    pub accent_base_height: f32,
    pub subscript_shift_down: f32,
    pub subscript_top_max: f32,
    pub subscript_baseline_drop_min: f32,
    pub superscript_shift_up: f32,
    pub superscript_shift_up_cramped: f32,
    pub superscript_bottom_min: f32,
    pub superscript_baseline_drop_max: f32,
    pub sub_superscript_gap_min: f32,
    pub superscript_bottom_max_with_subscript: f32,
    pub space_after_script: f32,
    pub upper_limit_gap_min: f32,
    pub upper_limit_baseline_rise_min: f32,
    pub lower_limit_gap_min: f32,
    pub lower_limit_baseline_drop_min: f32,
    /// Values that come in a pair are the compact style's, then the display style's.
    pub stack_top_shift_up: [f32; 2],
    pub stack_bottom_shift_down: [f32; 2],
    pub stack_gap_min: [f32; 2],
    pub stretch_stack_top_shift_up: f32,
    pub stretch_stack_bottom_shift_down: f32,
    pub stretch_stack_gap_above_min: f32,
    pub stretch_stack_gap_below_min: f32,
    pub fraction_numerator_shift_up: [f32; 2],
    pub fraction_denominator_shift_down: [f32; 2],
    pub fraction_numerator_gap_min: [f32; 2],
    pub fraction_denominator_gap_min: [f32; 2],
    pub fraction_rule_thickness: f32,
    pub overbar_vertical_gap: f32,
    pub overbar_extra_ascender: f32,
    pub underbar_vertical_gap: f32,
    pub underbar_extra_descender: f32,
    pub radical_vertical_gap: [f32; 2],
    pub radical_rule_thickness: f32,
    pub radical_extra_ascender: f32,
    pub radical_kern_before_degree: f32,
    pub radical_kern_after_degree: f32,
    /// A fraction of the radical's height, not a length.
    pub radical_degree_bottom_raise: f32,
}

impl MathConstants {
    /// The constants of a font with no `MATH` table, from its underline's thickness, its x-height and where its
    /// `OS/2` table puts scripts.
    fn fallback(thickness: f32, x: f32, subscript: f32, superscript: f32) -> MathConstants {
        let t = thickness;
        MathConstants {
            display_operator_min_height: 0.0,
            axis_height: 0.5 * x,
            accent_base_height: x,
            subscript_shift_down: subscript,
            subscript_top_max: 0.8 * x,
            subscript_baseline_drop_min: 0.0,
            superscript_shift_up: superscript,
            superscript_shift_up_cramped: superscript,
            superscript_bottom_min: 0.25 * x,
            superscript_baseline_drop_max: 0.0,
            sub_superscript_gap_min: 4.0 * t,
            superscript_bottom_max_with_subscript: 0.8 * x,
            space_after_script: 1.0 / 24.0,
            upper_limit_gap_min: 0.0,
            upper_limit_baseline_rise_min: 0.0,
            lower_limit_gap_min: 0.0,
            lower_limit_baseline_drop_min: 0.0,
            stack_top_shift_up: [0.0; 2],
            stack_bottom_shift_down: [0.0; 2],
            stack_gap_min: [3.0 * t, 7.0 * t],
            stretch_stack_top_shift_up: 0.0,
            stretch_stack_bottom_shift_down: 0.0,
            stretch_stack_gap_above_min: 0.0,
            stretch_stack_gap_below_min: 0.0,
            fraction_numerator_shift_up: [0.0; 2],
            fraction_denominator_shift_down: [0.0; 2],
            fraction_numerator_gap_min: [t, 3.0 * t],
            fraction_denominator_gap_min: [t, 3.0 * t],
            fraction_rule_thickness: t,
            overbar_vertical_gap: 3.0 * t,
            overbar_extra_ascender: t,
            underbar_vertical_gap: 3.0 * t,
            underbar_extra_descender: t,
            radical_vertical_gap: [1.25 * t, t + 0.25 * x],
            radical_rule_thickness: t,
            radical_extra_ascender: t,
            radical_kern_before_degree: 5.0 / 18.0,
            radical_kern_after_degree: -10.0 / 18.0,
            radical_degree_bottom_raise: 0.6,
        }
    }
}

/// What a font says of math, by [`FontId`] in the engine.
pub(crate) struct FontMath {
    pub(crate) constants: Arc<MathConstants>,
    table: Option<MathTable>,
}

/// Where a font's `MATH` table and the ones read with it are in its bytes.
struct MathTable {
    data: Arc<Vec<u8>>,
    math: usize,
    hmtx: usize,
    /// How many glyphs have an advance of their own in `hmtx`.
    advances: usize,
    /// One over the font's units per em.
    scale: f32,
}

/// A glyph's own values for math, in em.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct GlyphMath {
    /// How far a slanted glyph leans out over what follows it.
    pub italic: f32,
    /// Where an accent goes over it, from its left; `None` for its middle.
    pub accent: Option<f32>,
}

/// A glyph stretched to a size, or the one of its variants or the assembly of its parts that's nearest: in pixels,
/// its pieces' origins from the left of its baseline, up.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct MathShape {
    pieces: Vec<(u32, f32, f32)>,
    pub width: f32,
    pub ascent: f32,
    pub descent: f32,
    pub italic: f32,
}

/// One part of an assembly, in font units.
#[derive(Clone, Copy)]
struct Part {
    glyph: u32,
    start: f32,
    end: f32,
    advance: f32,
    extender: bool,
}

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    let b = data.get(at..at.checked_add(2)?)?;
    Some(u16::from_be_bytes([b[0], b[1]]))
}

fn i16_at(data: &[u8], at: usize) -> Option<i16> {
    u16_at(data, at).map(|v| v as i16)
}

fn u32_at(data: &[u8], at: usize) -> Option<usize> {
    let b = data.get(at..at.checked_add(4)?)?;
    usize::try_from(u32::from_be_bytes([b[0], b[1], b[2], b[3]])).ok()
}

/// Where table `tag` of the `index`th font in `data` starts.
fn table_at(data: &[u8], index: u32, tag: &[u8; 4]) -> Option<usize> {
    let font = if data.get(..4)? == b"ttcf" {
        u32_at(data, 12 + 4 * index as usize)?
    } else {
        0
    };
    let count = usize::from(u16_at(data, font + 4)?);
    (0..count).find_map(|i| {
        let record = font + 12 + 16 * i;
        (data.get(record..record + 4)? == tag).then(|| u32_at(data, record + 8))?
    })
}

/// The place of `glyph` in the coverage table at `at`.
fn covered(data: &[u8], at: usize, glyph: u32) -> Option<usize> {
    let glyph = u16::try_from(glyph).ok()?;
    let count = usize::from(u16_at(data, at + 2)?);
    let search = |size: usize, last: usize| {
        // The first record whose last glyph isn't before it.
        let (mut lo, mut hi) = (0, count);
        while lo < hi {
            let mid = (lo + hi) / 2;
            if u16_at(data, at + 4 + size * mid + last)? < glyph {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        (lo < count).then_some(lo)
    };
    match u16_at(data, at)? {
        1 => {
            let i = search(2, 0)?;
            (u16_at(data, at + 4 + 2 * i)? == glyph).then_some(i)
        }
        2 => {
            let r = at + 4 + 6 * search(6, 2)?;
            // Before the range's first glyph, it's in none.
            let past = glyph.checked_sub(u16_at(data, r)?)?;
            Some(usize::from(u16_at(data, r + 4)?) + usize::from(past))
        }
        _ => None,
    }
}

impl MathTable {
    fn read(data: &Arc<Vec<u8>>, index: u32, upem: f32) -> Option<MathTable> {
        let math = table_at(data, index, b"MATH")?;
        let hhea = table_at(data, index, b"hhea")?;
        Some(MathTable {
            data: data.clone(),
            math,
            hmtx: table_at(data, index, b"hmtx")?,
            advances: usize::from(u16_at(data, hhea + 34)?),
            scale: 1.0 / upem,
        })
    }

    /// Where the subtable whose offset is at `at` in the table at `base` starts, unless it has none.
    fn sub(&self, base: usize, at: usize) -> Option<usize> {
        let offset = usize::from(u16_at(&self.data, base + at)?);
        (offset != 0).then_some(base + offset)
    }

    fn constants(&self) -> Option<MathConstants> {
        let at = self.sub(self.math, 4)?;
        // The table's `i`th value record, its device table for small bitmap sizes left alone.
        let v = |i: usize| Some(f32::from(i16_at(&self.data, at + 8 + 4 * i)?) * self.scale);
        Some(MathConstants {
            display_operator_min_height: f32::from(u16_at(&self.data, at + 6)?) * self.scale,
            axis_height: v(1)?,
            accent_base_height: v(2)?,
            subscript_shift_down: v(4)?,
            subscript_top_max: v(5)?,
            subscript_baseline_drop_min: v(6)?,
            superscript_shift_up: v(7)?,
            superscript_shift_up_cramped: v(8)?,
            superscript_bottom_min: v(9)?,
            superscript_baseline_drop_max: v(10)?,
            sub_superscript_gap_min: v(11)?,
            superscript_bottom_max_with_subscript: v(12)?,
            space_after_script: v(13)?,
            upper_limit_gap_min: v(14)?,
            upper_limit_baseline_rise_min: v(15)?,
            lower_limit_gap_min: v(16)?,
            lower_limit_baseline_drop_min: v(17)?,
            stack_top_shift_up: [v(18)?, v(19)?],
            stack_bottom_shift_down: [v(20)?, v(21)?],
            stack_gap_min: [v(22)?, v(23)?],
            stretch_stack_top_shift_up: v(24)?,
            stretch_stack_bottom_shift_down: v(25)?,
            stretch_stack_gap_above_min: v(26)?,
            stretch_stack_gap_below_min: v(27)?,
            fraction_numerator_shift_up: [v(28)?, v(29)?],
            fraction_denominator_shift_down: [v(30)?, v(31)?],
            fraction_numerator_gap_min: [v(32)?, v(33)?],
            fraction_rule_thickness: v(34)?,
            fraction_denominator_gap_min: [v(35)?, v(36)?],
            overbar_vertical_gap: v(39)?,
            overbar_extra_ascender: v(41)?,
            underbar_vertical_gap: v(42)?,
            underbar_extra_descender: v(44)?,
            radical_vertical_gap: [v(45)?, v(46)?],
            radical_rule_thickness: v(47)?,
            radical_extra_ascender: v(48)?,
            radical_kern_before_degree: v(49)?,
            radical_kern_after_degree: v(50)?,
            radical_degree_bottom_raise: f32::from(i16_at(&self.data, at + 212)?) / 100.0,
        })
    }

    /// `glyph`'s value in the glyph information subtable whose offset is the `slot`th (0 for italic corrections, 1
    /// for accent attachments), in em.
    fn glyph_value(&self, slot: usize, glyph: u32) -> Option<f32> {
        let values = self.sub(self.sub(self.math, 6)?, 2 * slot)?;
        let i = covered(&self.data, self.sub(values, 0)?, glyph)?;
        (i < usize::from(u16_at(&self.data, values + 2)?))
            .then(|| i16_at(&self.data, values + 4 + 4 * i))?
            .map(|v| f32::from(v) * self.scale)
    }

    fn glyph(&self, glyph: u32) -> GlyphMath {
        GlyphMath {
            italic: self.glyph_value(0, glyph).unwrap_or(0.0),
            accent: self.glyph_value(1, glyph),
        }
    }

    /// `glyph`'s advance, in em.
    fn advance(&self, glyph: u32) -> f32 {
        let i = (glyph as usize).min(self.advances.saturating_sub(1));
        u16_at(&self.data, self.hmtx + 4 * i).map_or(0.0, |v| f32::from(v) * self.scale)
    }

    /// Where `glyph`'s construction for stretching up and down (or across) is.
    fn construction(&self, glyph: u32, vertical: bool) -> Option<usize> {
        let variants = self.sub(self.math, 8)?;
        let i = covered(&self.data, self.sub(variants, if vertical { 2 } else { 4 })?, glyph)?;
        let tall = usize::from(u16_at(&self.data, variants + 6)?);
        let count = usize::from(u16_at(&self.data, variants + if vertical { 6 } else { 8 })?);
        let slot = if vertical { i } else { tall + i };
        (i < count).then(|| self.sub(variants, 10 + 2 * slot))?
    }

    /// The assembly of the construction at `at`: its parts and its italic correction in em.
    fn assembly(&self, at: usize) -> Option<(Vec<Part>, f32)> {
        let a = self.sub(at, 0)?;
        let d = &self.data;
        let count = usize::from(u16_at(d, a + 4)?);
        let parts = (0..count)
            .map(|i| {
                let p = a + 6 + 10 * i;
                let units = |o: usize| u16_at(d, p + o).map(f32::from);
                Some(Part {
                    glyph: u32::from(u16_at(d, p)?),
                    start: units(2)?,
                    end: units(4)?,
                    advance: units(6)?,
                    extender: u16_at(d, p + 8)? & 1 != 0,
                })
            })
            .collect::<Option<Vec<Part>>>()?;
        Some((parts, f32::from(i16_at(d, a)?) * self.scale))
    }

    /// The parts of an assembly at least `target` font units long, in order, each with how far along it starts, and
    /// how long it is; `None` for parts that can't be joined.
    fn assemble(&self, parts: &[Part], target: f32) -> Option<(Vec<(u32, f32)>, f32)> {
        let overlap = f32::from(u16_at(&self.data, self.sub(self.math, 8)?)?);
        let sums = |extender: bool| {
            let of = parts.iter().filter(move |p| p.extender == extender);
            (of.clone().map(|p| p.advance).sum::<f32>(), of.count())
        };
        let ((fixed, n_fixed), (extended, n_extended)) = (sums(false), sums(true));
        let grows = extended - overlap * n_extended as f32;
        if n_extended == 0 || grows <= 0.0 {
            return None;
        }
        // How many times the extenders repeat for the assembly, joined with the least overlap, to reach.
        let short = target - fixed + overlap * (n_fixed as f32 - 1.0);
        let repeat = (short / grows).ceil().max(0.0) as usize;
        let count = n_fixed + repeat.checked_mul(n_extended)?;
        if count == 0 || count > MOST_PARTS {
            return None;
        }
        let whole = fixed + repeat as f32 * extended;
        // Then as much overlap as brings it back to its target, within what each joint allows.
        let mut join = overlap;
        if count > 1 {
            join = (whole - target) / (count - 1) as f32;
            for (i, p) in parts.iter().enumerate() {
                if p.extender || i + 1 < parts.len() {
                    join = join.min(p.end);
                }
                if p.extender || i > 0 {
                    join = join.min(p.start);
                }
            }
            join = join.max(overlap);
        }
        let mut placed = Vec::with_capacity(count);
        let mut at = 0.0;
        for p in parts {
            for _ in 0..if p.extender { repeat } else { 1 } {
                placed.push((p.glyph, at));
                at += p.advance - join;
            }
        }
        Some((placed, whole - join * (count - 1) as f32))
    }
}

impl TextEngine {
    /// Adds the built-in math font, unless there's a face for the `math` family: asked for the first time a page
    /// names it, so one with no math on it never decodes it.
    pub(crate) fn add_math_face(&mut self) {
        if self.faces.iter().any(|f| !f.system && f.family == MATH_FAMILY) {
            return;
        }
        // Every engine shares its bytes, decoded once.
        static BYTES: OnceLock<Option<Arc<Vec<u8>>>> = OnceLock::new();
        let bytes = BYTES.get_or_init(|| font_file(STIX).ok().map(|b| Arc::new(b.into_owned())));
        if let Some(data) = bytes {
            self.faces.push(Face {
                family: MATH_FAMILY.into(),
                data: data.clone(),
                index: 0,
                info: FaceInfo::default(),
                reach: tuned::FaceReach::of(data, 0, &FaceInfo::default()),
                system: false,
                ranges: None,
            });
        }
    }

    /// What `font` says of math, read the first time it's asked.
    pub(crate) fn font_math(&mut self, font: FontId) -> Arc<FontMath> {
        if let Some(m) = self.maths.get(&font) {
            return m.clone();
        }
        let (face, _) = self.instance_of[font.0 as usize];
        let (data, index) = (self.faces[face].data.clone(), self.faces[face].index);
        let upem = self.fonts[font.0 as usize].units_per_em().max(1.0);
        let table = MathTable::read(&data, index, upem);
        let constants = table.as_ref().and_then(MathTable::constants).unwrap_or_else(|| {
            let os2 = table_at(&data, index, b"OS/2");
            // `ySubscriptYOffset` and `ySuperscriptYOffset`.
            let shift = |at: usize| {
                let v = os2.and_then(|t| i16_at(&data, t + at)).unwrap_or(0);
                f32::from(v) / upem
            };
            let thickness = self.underline(font).1;
            let x = self.font_edges(font).x_height;
            MathConstants::fallback(thickness, x, shift(16), shift(24))
        });
        let math = Arc::new(FontMath {
            constants: Arc::new(constants),
            table,
        });
        self.maths.insert(font, math.clone());
        math
    }

    /// `glyph`'s own values for math.
    pub(crate) fn glyph_math(&mut self, font: FontId, glyph: u32) -> GlyphMath {
        let math = self.font_math(font);
        math.table.as_ref().map_or(GlyphMath::default(), |t| t.glyph(glyph))
    }

    /// The glyph `font` draws `c` with, if it has one.
    pub(crate) fn glyph_of(&self, font: FontId, c: char) -> Option<u32> {
        self.fonts.get(font.0 as usize)?.glyph(c)
    }

    /// `glyph` of `font`, at `size`, stretched to at least `target` pixels up and down (or across): as it is when
    /// that's enough, or else the first of its variants that is, or its parts put together, or the biggest of its
    /// variants. `None` when the font has nothing to stretch it with.
    pub(crate) fn stretch_glyph(
        &mut self,
        font: FontId,
        glyph: u32,
        size: f32,
        target: f32,
        vertical: bool,
    ) -> Option<MathShape> {
        let math = self.font_math(font);
        let t = math.table.as_ref()?;
        let at = t.construction(glyph, vertical)?;
        // In font units.
        let target = target / size / t.scale;
        let single = |e: &mut TextEngine, glyph: u32| {
            let [bottom, top] = e.glyph_ink(font, glyph).unwrap_or([0.0; 2]);
            MathShape {
                pieces: vec![(glyph, 0.0, 0.0)],
                width: t.advance(glyph) * size,
                ascent: top * size,
                descent: -bottom * size,
                italic: t.glyph(glyph).italic * size,
            }
        };
        let base = single(self, glyph);
        let long = if vertical {
            base.ascent + base.descent
        } else {
            base.width
        };
        // Within a rounding error is enough.
        let enough = target - 0.5;
        if long / size / t.scale >= enough {
            return Some(base);
        }
        let count = usize::from(u16_at(&t.data, at + 2)?);
        let mut biggest = None;
        for i in 0..count {
            let record = at + 4 + 4 * i;
            let (Some(variant), Some(measure)) = (u16_at(&t.data, record), u16_at(&t.data, record + 2)) else {
                break;
            };
            biggest = Some(u32::from(variant));
            if f32::from(measure) >= enough {
                return Some(single(self, u32::from(variant)));
            }
        }
        let made = t
            .assembly(at)
            .and_then(|(parts, italic)| t.assemble(&parts, target).map(|(placed, long)| (placed, long, italic)));
        let Some((placed, long, italic)) = made else {
            return Some(single(self, biggest.unwrap_or(glyph)));
        };
        let px = t.scale * size;
        // Lying down, it reaches as far as its parts do, which may all be above the baseline or below it.
        let reach = if vertical { 0.0 } else { f32::NEG_INFINITY };
        let mut shape = MathShape {
            italic: italic * size,
            ascent: reach,
            descent: reach,
            ..MathShape::default()
        };
        for (glyph, along) in placed {
            let [bottom, top] = self.glyph_ink(font, glyph).unwrap_or([0.0; 2]);
            if vertical {
                // From the bottom up, each part sitting on where it starts whatever its own baseline is.
                shape.pieces.push((glyph, 0.0, along * px - bottom * size));
                shape.width = shape.width.max(t.advance(glyph) * size);
            } else {
                shape.pieces.push((glyph, along * px, 0.0));
                shape.ascent = shape.ascent.max(top * size);
                shape.descent = shape.descent.max(-bottom * size);
            }
        }
        if vertical {
            shape.ascent = long * px;
        } else {
            shape.width = long * px;
        }
        Some(shape)
    }
}

impl TextEngine {
    /// The sign `font` draws `c` with, at `size` and at least `target` pixels tall: as tall as it has, or as it is
    /// when it can't be stretched, and nothing when the font has none.
    pub(crate) fn math_sign(&mut self, font: FontId, c: char, size: f32, target: f32) -> MathShape {
        let Some(glyph) = self.glyph_of(font, c) else {
            return MathShape::default();
        };
        if let Some(shape) = self.stretch_glyph(font, glyph, size, target, true) {
            return shape;
        }
        let [bottom, top] = self.glyph_ink(font, glyph).unwrap_or([0.0; 2]);
        MathShape {
            pieces: vec![(glyph, 0.0, 0.0)],
            width: self.glyph_advance(font, glyph) * size,
            ascent: top * size,
            descent: -bottom * size,
            italic: 0.0,
        }
    }

    /// `glyph`'s advance in em, as the font's `hmtx` table has it.
    fn glyph_advance(&self, font: FontId, glyph: u32) -> f32 {
        let (face, _) = self.instance_of[font.0 as usize];
        let (data, index) = (&self.faces[face].data, self.faces[face].index);
        let advance = || {
            let count = usize::from(u16_at(data, table_at(data, index, b"hhea")? + 34)?);
            let at = (glyph as usize).min(count.checked_sub(1)?);
            u16_at(data, table_at(data, index, b"hmtx")? + 4 * at)
        };
        advance().map_or(0.0, f32::from) / self.fonts[font.0 as usize].units_per_em().max(1.0)
    }
}

impl MathShape {
    /// It as a paragraph of one line, standing for text `len` bytes long styled `style`, as tall as its ink, with
    /// its baseline moved down by `drop`.
    pub(crate) fn paragraph(&self, font: FontId, size: f32, style: u32, len: usize, drop: f32) -> Paragraph {
        let (ascent, descent) = (self.ascent - drop, self.descent + drop);
        let last = self.pieces.len().saturating_sub(1);
        let glyphs: Vec<Glyph> = self
            .pieces
            .iter()
            .enumerate()
            .map(|(i, &(glyph, x, up))| Glyph {
                font,
                glyph,
                x,
                y: ascent + drop - up,
                // The pieces are one character: the last ends where it does.
                advance: if i == last { self.width - x } else { 0.0 },
                size,
                style,
                cluster: 0,
            })
            .collect();
        let mut lines = Few::default();
        lines.push(Line {
            range: 0..len,
            glyphs: 0..glyphs.len(),
            x: 0.0,
            width: self.width,
            top: 0.0,
            baseline: ascent,
            height: ascent + descent,
            inset: [0.0; 2],
            rtl: false,
        });
        Paragraph {
            glyphs,
            lines,
            height: ascent + descent,
            content_width: self.width,
            id: paragraph_id(),
            one_style: false,
            clamped: false,
        }
    }
}

#[cfg(test)]
mod tests;
