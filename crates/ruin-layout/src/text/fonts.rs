//! Fonts: registered and system faces, choosing one for a family, fallbacks, instances and metrics.

use super::tuned::Making;
use super::*;
use crate::style::computed::{FontStyle, StyleSynthesis};
use crate::style::font_face::FontFaceRule;
use glyphux_gpu::glyphux::io::font::FontMetrics;
use ruin_css::Change;
use ruin_css::sort::Sort as _;

/// The size installed fonts that draw each size its own way are drawn for, at any size: the body text of a phone's
/// apps. Such a font may start out drawn for headings, as Apple's do, whose thin strokes are lost in text.
pub(super) const OPTICAL_SIZE: f32 = 17.0;

/// The family of a page's faces whose name is empty (`font-family: ""`), as one that isn't in any family has none.
const NAMELESS: &str = "\0";

impl Face {
    /// Its family as a page names it, lowercase.
    pub(super) fn name(&self) -> &str {
        if self.family == NAMELESS { "" } else { &self.family }
    }
}

/// What a font's file and its rule say of the features text in it has, for
/// [`font_features`](crate::layout::font_features).
#[derive(Clone, Copy)]
pub(crate) struct FaceFeatures<'a> {
    /// Its family, lowercase.
    pub family: &'a str,
    /// Its rule's `font-feature-settings`.
    pub settings: &'a [([u8; 4], u32)],
    /// Whether it joins letters by itself.
    pub ligates: bool,
}

impl TextEngine {
    pub(crate) fn features_of(&self, font: FontId) -> FaceFeatures<'_> {
        let face = &self.faces[self.instance_of[font.0 as usize].0];
        FaceFeatures {
            family: face.name(),
            settings: face.reach.features.as_deref().unwrap_or(&[]),
            ligates: face.reach.ligates,
        }
    }

    /// An engine that chooses fonts as this one does, sharing their data, with nothing shaped yet: for measuring where
    /// this one is only to be read.
    #[doc(hidden)]
    pub fn alike(&self) -> TextEngine {
        TextEngine {
            faces: self.faces.clone(),
            system_fonts: self.system_fonts,
            looked_up: self.looked_up.clone(),
            installed: self.installed,
            ..TextEngine::new()
        }
    }

    /// Registers a font file under a family name. Returns its face index, or `None` if it isn't a font.
    pub fn add_face(&mut self, family: &str, data: Vec<u8>, info: FaceInfo) -> Option<usize> {
        self.add_face_for(family, data, info, &[])
    }

    /// [`TextEngine::add_face`] for some characters only (CSS `unicode-range`): `ranges`, inclusive, or every
    /// character the font has when it's empty. A family's faces of the same weight and style (the same `info`)
    /// make one font, each drawing its own characters, the newest first where they overlap.
    pub fn add_face_for(
        &mut self,
        family: &str,
        data: Vec<u8>,
        info: FaceInfo,
        ranges: &[(u32, u32)],
    ) -> Option<usize> {
        let reach = tuned::FaceReach::of(&data, 0, &info);
        self.push_face(family, data, info, ranges, reach)
    }

    /// Adds the font file `data` as the face `rule` makes of it.
    #[doc(hidden)]
    pub fn add_ruled_face(&mut self, rule: &FontFaceRule, data: Vec<u8>) -> Option<usize> {
        let (info, reach) = tuned::FaceReach::ruled(&data, rule);
        self.push_face(&rule.family, data, info, &rule.ranges, reach)
    }

    /// Draws with `upright` and `italic`, variable fonts, where it would with the built-in ones: `ruin-conform` has lines of
    /// whole pixels so in a page that asks for a font that isn't there. Before anything is laid out.
    #[doc(hidden)]
    pub fn stand_in_for_builtin(&mut self, upright: Vec<u8>, italic: Vec<u8>) {
        debug_assert!(self.fonts.is_empty());
        for (face, data) in self.faces[self.builtin..].iter_mut().zip([upright, italic]) {
            face.reach = tuned::FaceReach::of(&data, 0, &face.info);
            face.data = Arc::new(data).into();
        }
    }

    fn push_face(
        &mut self,
        family: &str,
        data: Vec<u8>,
        info: FaceInfo,
        ranges: &[(u32, u32)],
        reach: tuned::FaceReach,
    ) -> Option<usize> {
        let data = Arc::new(data);
        // Check it parses before keeping it.
        ShapingFont::new(u32::MAX, data.clone(), 0)?;
        let ranges = (!ranges.is_empty()).then(|| {
            let mut r: Vec<(u32, u32)> = ranges.iter().map(|&(a, b)| (a.min(b), a.max(b))).collect();
            r.order();
            let mut merged: Vec<(u32, u32)> = Vec::with_capacity(r.len());
            for (lo, hi) in r {
                match merged.last_mut() {
                    Some(last) if lo <= last.1.saturating_add(1) => last.1 = last.1.max(hi),
                    _ => merged.push((lo, hi)),
                }
            }
            Ranges::from(merged)
        });
        // A family may now have a better face, and what was shaped in it other characters.
        self.forget_shaped();
        let family = match family.trim() {
            "" => NAMELESS.into(),
            family => family.to_ascii_lowercase(),
        };
        self.faces.push(Face {
            family,
            reach,
            data: data.into(),
            index: 0,
            info,
            system: false,
            ranges,
        });
        Some(self.faces.len() - 1)
    }

    /// Registers a font for characters that no font a page chose nor the built-in Inter has: Arabic, Hebrew, CJK
    /// or symbols, say, on a host with no installed fonts to fall back to (the web) or one that draws the same
    /// everywhere. Fallbacks are looked in in the order they were added, before the platform's fallback fonts
    /// (see [`TextEngine::set_system_fonts`]), at the weight of the text they stand in for where they have a
    /// `wght` axis (`info.variable_weight`). Returns false, adding nothing, if it isn't a font or was added
    /// already. A family names it only once it's also added with [`TextEngine::add_face`].
    pub fn add_fallback_face(&mut self, font: &FallbackFont) -> bool {
        let added = |face: &Face| face.family.is_empty() && face.data.are(&font.data);
        if self.faces.iter().any(added) || ShapingFont::new(u32::MAX, font.data.clone(), 0).is_none() {
            return false;
        }
        self.faces.push(Face {
            family: String::new(),
            reach: tuned::FaceReach::of(&font.data, 0, &font.info),
            data: font.data.clone().into(),
            index: 0,
            info: font.info,
            system: false,
            ranges: None,
        });
        let font = self.instance(self.faces.len() - 1, 400);
        self.added_fallbacks.push(font);
        // What was shaped may have had characters no font had.
        self.forget_shaped();
        true
    }

    /// Whether characters no font of a run has are looked for in fallback fonts: the host's, or the platform's.
    pub(crate) fn falls_back(&self) -> bool {
        self.system_fonts || !self.added_fallbacks.is_empty()
    }

    /// Lets go of every shaped paragraph, when what fonts are chosen or fall back has changed.
    pub(super) fn forget_shaped(&mut self) {
        self.chosen.clear();
        self.shaped.clear();
        self.boxed.clear();
        self.entries.clear();
        self.marks.clear();
        self.free_entries.clear();
        self.emoji_fonts = None;
        self.restart_chains();
    }

    /// Whether families no font was added for are looked for among the fonts installed on the machine, as a
    /// browser looks for them. Off, the default, every machine draws a page the same way: generic families and
    /// the usual system font names are the built-in Inter, and other families fall back to it. On:
    ///
    /// - a family is the installed font of that name (any case, any of its localized names), its faces matched by
    ///   weight and style; the first family in a list that's installed is chosen;
    /// - `sans-serif`, `serif`, `monospace`, `system-ui` (and `-apple-system` on macOS) are the platform's
    ///   defaults for them, and a list with none installed falls back to Inter;
    /// - characters neither the chosen font nor Inter has are drawn from the platform's fallback fonts (CJK,
    ///   symbols and other scripts), loaded the first time a page needs them.
    ///
    /// The font directories are read once, the first time a family is looked for, and a family's files when it's
    /// first used. Fonts added with [`TextEngine::add_face`] come first either way.
    pub fn set_system_fonts(&mut self, on: bool) -> Change {
        if self.system_fonts == on {
            return Change::Unchanged;
        }
        self.system_fonts = on;
        // What was chosen and shaped may change.
        self.forget_shaped();
        Change::Changed
    }

    /// Whether installed fonts are used: see [`TextEngine::set_system_fonts`].
    pub fn system_fonts(&self) -> bool {
        self.system_fonts
    }

    /// The font for the first family in `families` that's registered (generic names fall back to the built-in),
    /// at the nearest weight, italic or leaning if asked and available.
    pub fn choose(&mut self, families: &[Arc<str>], weight: u16, style: FontStyle) -> FontChoice {
        self.choose_as(
            families,
            tuned::Wanted {
                weight,
                style,
                ..tuned::Wanted::REGULAR
            },
            None,
            None,
        )
    }

    /// The font for `families` nearest the one `wanted`, for text of `size` with `details` (all initial when `None`).
    pub(super) fn choose_as(
        &mut self,
        families: &[Arc<str>],
        wanted: tuned::Wanted,
        details: Option<&Arc<FontDetails>>,
        size: Option<f32>,
    ) -> FontChoice {
        let same = |k: &[Arc<str>]| {
            k.len() == families.len() && k.iter().zip(families).all(|(a, b)| Arc::ptr_eq(a, b) || a == b)
        };
        let alike = |d: Option<&Arc<FontDetails>>| match (d, details) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b) || a == b,
            (a, b) => a.is_none() && b.is_none(),
        };
        if let Some(c) = self.chosen.iter().rev().find(|c| {
            c.wanted == wanted && (c.size.is_none() || c.size == size) && same(&c.families) && alike(c.details.as_ref())
        }) {
            return c.choice;
        }
        let (choice, sized) = self.choose_uncached(families, wanted, details, size);
        if self.chosen.len() == CHOSEN_KEPT {
            self.chosen.remove(0);
        }
        self.chosen.push(Chosen {
            families: families.into(),
            wanted,
            details: details.cloned(),
            size: size.filter(|_| sized),
            choice,
        });
        choice
    }

    /// Whether text asking for `families` is drawn in one of them, rather than in the built-in font for want of any:
    /// a face added, an installed one where those are used, or a sans-serif family the built-in stands for.
    pub fn has_family(&mut self, families: &[Arc<str>]) -> bool {
        families.iter().map(|f| f.trim()).any(|f| {
            SANS.iter().any(|s| s.eq_ignore_ascii_case(f))
                || (cfg!(feature = "math") && f.eq_ignore_ascii_case("math"))
                || self.registered_face(f, tuned::Wanted::REGULAR).is_some()
                || (self.system_fonts && self.system_face(f, tuned::Wanted::REGULAR).is_some())
        })
    }

    /// The characters of `text` that show and that no font here has, whatever font the text asks for: not one added, the
    /// built-in font, or an installed one where those are used. They're drawn as empty boxes.
    pub fn lacks(&mut self, text: &str) -> Vec<char> {
        let fonts: Vec<FontId> = (0..self.faces.len()).map(|face| self.instance(face, 400)).collect();
        let mut lacks = self.missing(text, &fonts, None);
        if !lacks.is_empty() && self.falls_back() {
            let found = self.fallbacks_for(&lacks.iter().collect::<String>(), &fonts, false);
            lacks.retain(|&c| !found.iter().any(|f| self.fonts[f.0 as usize].has_glyph(c)));
        }
        lacks
    }

    /// The font for `families`, and whether it's drawn for the text's `size`.
    fn choose_uncached(
        &mut self,
        families: &[Arc<str>],
        wanted: tuned::Wanted,
        given: Option<&Arc<FontDetails>>,
        size: Option<f32>,
    ) -> (FontChoice, bool) {
        let details = &given.map_or_else(FontDetails::default, |d| (**d).clone());
        #[cfg(feature = "math")]
        if families
            .iter()
            .any(|f| f.trim().eq_ignore_ascii_case(math::MATH_FAMILY))
        {
            self.add_math_face();
        }
        let named = (0..families.len()).find_map(|i| Some((i, self.face_of(families[i].trim(), wanted)?)));
        let (at, face) = named.unwrap_or_else(|| (families.len(), self.builtin_face(wanted).unwrap_or(self.builtin)));
        let families = &families[at..];
        let leaning = !matches!(wanted.style, FontStyle::Normal | FontStyle::Oblique(0.0));
        let may_lean = match details.synthesis.style {
            StyleSynthesis::Auto => true,
            StyleSynthesis::None => false,
            StyleSynthesis::ObliqueOnly => wanted.style != FontStyle::Italic,
        };
        let synthetic_italic = leaning && !self.faces[face].reach.leans() && may_lean;
        let alike = self.faces_alike(face);
        if alike.len() > 1 || self.faces[face].ranges.is_some() {
            let (font, mut sized) = self.tuned(alike[0], wanted, details, size);
            let mut rest: Vec<FontId> = Vec::with_capacity(alike.len() - 1);
            for &f in &alike[1..] {
                let (font, by_size) = self.tuned(f, wanted, details, size);
                sized |= by_size;
                rest.push(font);
            }
            self.own_way[font.0 as usize] = true;
            if !rest.is_empty() {
                self.segments.insert(font, rest.into());
            }
            let font = self.chained(font, face, families, wanted, given);
            return (FontChoice { font, synthetic_italic }, sized);
        }
        let (font, sized) = self.tuned(face, wanted, details, size);
        let font = self.chained(font, face, families, wanted, given);
        (FontChoice { font, synthetic_italic }, sized)
    }

    /// The faces of `face`'s family alike to it, newest first, if any draws only some characters: they're one font.
    /// `face` alone otherwise.
    pub(super) fn faces_alike(&self, face: usize) -> Vec<usize> {
        if self.faces.iter().all(|f| f.ranges.is_none()) {
            return vec![face];
        }
        let chosen = &self.faces[face];
        let alike = |&i: &usize| {
            let f = &self.faces[i];
            f.system == chosen.system
                && self.is_builtin(i) == self.is_builtin(face)
                && f.info == chosen.info
                && f.reach.fits == chosen.reach.fits
                && f.family == chosen.family
        };
        (0..self.faces.len()).rev().filter(alike).collect()
    }

    /// The best face of `family`, installed ones among them where they're used.
    pub(super) fn face_of(&mut self, family: &str, wanted: tuned::Wanted) -> Option<usize> {
        if self.system_fonts {
            self.registered_face(family, wanted)
                .or_else(|| self.system_face(family, wanted))
        } else {
            self.best_face(family, wanted)
        }
    }

    /// The fonts a run in `font` looks in first: it, then the rest of its family's faces alike to it (see
    /// [`TextEngine::add_face_for`]).
    pub(crate) fn segments_of(&self, font: FontId) -> &[FontId] {
        self.segments.get(&font).map_or(&[], |s| s)
    }

    /// Whether `font` draws `c`: has it, among the characters it's for.
    pub(crate) fn draws(&self, font: FontId, c: char) -> bool {
        let i = font.0 as usize;
        self.fonts[i].has_glyph(c) && in_ranges(&self.ranges[i], c)
    }

    /// The best face of `family` (any case: names are stored lowercase), generic names standing for the built-in
    /// font when no face of theirs was added.
    pub(crate) fn best_face(&self, family: &str, wanted: tuned::Wanted) -> Option<usize> {
        let generic = GENERIC.iter().any(|g| g.eq_ignore_ascii_case(family));
        let face = self.registered_face(family, wanted);
        face.or_else(|| if generic { self.builtin_face(wanted) } else { None })
    }

    /// The best face of `family` the engine has, by width, style and then weight: added, built in, or, when it has
    /// none of those and installed fonts are used, installed. As a page's own fonts hide a browser's installed
    /// ones of the same name, a family the host or a page added faces to is those faces alone.
    pub(crate) fn registered_face(&self, family: &str, wanted: tuned::Wanted) -> Option<usize> {
        let family = if family.is_empty() { NAMELESS } else { family };
        let named = |f: &Face| f.family.eq_ignore_ascii_case(family);
        self.nearest(wanted, |i, f| !f.system && !self.is_builtin(i) && named(f))
            .or_else(|| self.nearest(wanted, |i, f| self.is_builtin(i) && named(f)))
            .or_else(|| {
                let installed = |_, f: &Face| self.system_fonts && f.system && named(f);
                self.nearest(wanted, installed)
            })
    }

    /// The built-in font's face for `wanted`.
    pub(super) fn builtin_face(&self, wanted: tuned::Wanted) -> Option<usize> {
        self.nearest(wanted, |i, _| self.is_builtin(i))
    }

    /// Whether face `i` is one of the built-in font's two.
    pub(super) fn is_builtin(&self, i: usize) -> bool {
        (self.builtin..self.builtin + 2).contains(&i)
    }

    /// The face nearest `wanted` of those that are `among`.
    fn nearest(&self, wanted: tuned::Wanted, among: impl Fn(usize, &Face) -> bool) -> Option<usize> {
        // Of two alike the newer, as CSS has it of two rules: a page's rather than one the host added.
        let faces = self.faces.iter().enumerate().rev().filter(|&(i, f)| among(i, f));
        faces.min_by_key(|(_, f)| tuned::face_order(f, wanted)).map(|(i, _)| i)
    }

    /// The best installed face of `family`, or of the platform's fonts for it when it's a generic family.
    pub(crate) fn system_face(&mut self, family: &str, wanted: tuned::Wanted) -> Option<usize> {
        let family = family.to_lowercase();
        let names = match platform_families(&family) {
            Some(names) => names,
            None => &[family.as_str()][..],
        };
        names
            .iter()
            .find_map(|name| self.load_system(name).then(|| self.registered_face(name, wanted))?)
    }

    /// Adds the installed faces of `family` (lowercase), once; whether it has any.
    pub(crate) fn load_system(&mut self, family: &str) -> bool {
        if let Some(&found) = self.looked_up.get(family) {
            return found;
        }
        let mut files: Vec<(&std::path::Path, Arc<Vec<u8>>)> = Vec::new();
        let mut found = false;
        let installed = self.installed.unwrap_or_else(system::Fonts::installed);
        for face in installed.faces(family) {
            let data = match files.iter().find(|(p, _)| *p == face.path) {
                Some((_, data)) => data.clone(),
                None => {
                    let Some(data) = system::read(&face.path) else { continue };
                    files.push((&face.path, data.clone()));
                    data
                }
            };
            if ShapingFont::new(u32::MAX, data.clone(), face.index).is_none() {
                continue;
            }
            self.faces.push(Face {
                family: family.to_string(),
                reach: tuned::FaceReach::of(&data, face.index, &face.info),
                data: data.into(),
                index: face.index,
                info: face.info,
                system: true,
                ranges: None,
            });
            found = true;
        }
        self.looked_up.insert(family.to_string(), found);
        found
    }

    /// The fallback fonts that have characters of `text` no font in `ids` nor the built-in has: the host's, then
    /// with installed fonts the platform's, in its order, loading more of them as needed, those of Nastaliq first
    /// when the text is read in it (`nastaliq`). Empty when every character is covered.
    pub(crate) fn fallbacks_for(&mut self, text: &str, ids: &[FontId], nastaliq: bool) -> Vec<FontId> {
        let builtin = self.instance(self.builtin, 400);
        let mut missing = self.missing(text, ids, Some(builtin));
        let mut extra = Vec::new();
        let added = self.added_fallbacks.len();
        if nastaliq
            && self.system_fonts
            && missing.iter().any(|&c| arabic_letter(c))
            && !self
                .added_fallbacks
                .iter()
                .any(|f| self.fonts[f.0 as usize].has_glyph('\u{6d2}'))
            && let Some(font) = self.nastaliq()
        {
            let f = &self.fonts[font.0 as usize];
            missing.retain(|&c| !f.has_glyph(c));
            extra.push(font);
        }
        let mut i = 0;
        while !missing.is_empty() {
            let font = if i < added {
                self.added_fallbacks[i]
            } else if !self.system_fonts {
                break;
            } else {
                match self.fallback_fonts.get(i - added) {
                    Some(&f) => f,
                    None => match self.next_fallback() {
                        Some(f) => f,
                        None => break,
                    },
                }
            };
            i += 1;
            let f = &self.fonts[font.0 as usize];
            let before = missing.len();
            missing.retain(|&c| !f.has_glyph(c));
            if missing.len() < before {
                extra.push(font);
            }
        }
        extra
    }

    /// `extra`, fallbacks [`TextEngine::fallbacks_for`] found, for text in `font`: the host's at its weight, and all
    /// at its size.
    pub(crate) fn fallbacks_at_weight_of(&mut self, font: FontId, extra: &[FontId], out: &mut Vec<FontId>) {
        let weight = self.instance_of[font.0 as usize].1;
        out.clear();
        for &e in extra {
            let (face, at) = self.instance_of[e.0 as usize];
            let weighted =
                at != weight && self.faces[face].info.variable_weight.is_some() && self.added_fallbacks.contains(&e);
            let e = if weighted { self.instance(face, weight) } else { e };
            out.push(self.adjusted_like(font, e));
        }
    }

    /// The first of [`NASTALIQ_FAMILIES`] that's installed.
    fn nastaliq(&mut self) -> Option<FontId> {
        let name = NASTALIQ_FAMILIES.iter().find(|name| self.load_system(name))?;
        let face = self.registered_face(name, tuned::Wanted::REGULAR)?;
        Some(self.instance(face, 400))
    }

    /// Loads the next of the platform's fallback fonts that's installed.
    pub(crate) fn next_fallback(&mut self) -> Option<FontId> {
        let families = fallback_families();
        while let Some(name) = families.get(self.fallbacks_tried) {
            self.fallbacks_tried += 1;
            if self.load_system(name)
                && let Some(face) = self.registered_face(name, tuned::Wanted::REGULAR)
            {
                let font = self.instance(face, 400);
                self.fallback_fonts.push(font);
                return Some(font);
            }
        }
        None
    }

    pub(crate) fn instance(&mut self, face: usize, weight: u16) -> FontId {
        if let Some(&id) = self.instances.get(&(face, weight)) {
            return id;
        }
        let f = &self.faces[face];
        let wght = f.info.variable_weight.map(|_| f32::from(weight));
        let opsz = f.system.then_some(OPTICAL_SIZE);
        let axes = [(*b"wght", wght), (*b"opsz", opsz)];
        let axes: Vec<_> = axes.into_iter().filter_map(|(tag, v)| Some((tag, v?))).collect();
        let making = Making {
            axes: &axes,
            bold: false,
            scale: 1.0,
            palette: None,
        };
        let id = self.make_instance(face, weight, making);
        self.instances.insert((face, weight), id);
        id
    }

    /// Another font that's drawn as `font` is.
    pub(super) fn copy_of(&mut self, font: FontId) -> FontId {
        let (face, weight) = self.instance_of[font.0 as usize];
        let made = self.glyphs.fonts()[font.0 as usize].clone();
        let copy = self.make_instance(face, weight, made.made());
        if let Some(&drawn) = self.drawn.get(&font) {
            self.drawn.insert(copy, drawn);
        }
        copy
    }

    /// A new font: `face` as `making` has it, `weight` the one it stands for.
    pub(super) fn make_instance(&mut self, face: usize, weight: u16, making: Making<'_>) -> FontId {
        let Making {
            axes,
            bold,
            scale,
            palette,
        } = making;
        let id = FontId(self.fonts.len() as u32);
        let f = &self.faces[face];
        let mut font = ShapingFont::new(id.0, f.data.shared(), f.index).expect("checked when added");
        if !axes.is_empty() {
            let named = |(tag, v): &'_ ([u8; 4], f32)| (String::from_utf8_lossy(tag).into_owned(), *v);
            let named: Vec<(String, f32)> = axes.iter().map(named).collect();
            let named: Vec<(&str, f32)> = named.iter().map(|(tag, v)| (tag.as_str(), *v)).collect();
            font = font.with_variations(id.0, &named);
        }
        if scale != 1.0 {
            font = font.scaled(id.0, scale);
        }
        let set = f.reach.metrics;
        if set.ascent.is_some() || set.descent.is_some() || set.line_gap.is_some() {
            let m = font.metrics();
            let own = |set: Option<f32>, own: f64| set.map_or(own, |v| f64::from(v * scale));
            let gap = own(set.line_gap, m.line_height - (m.ascender - m.descender));
            let (ascender, descender) = (own(set.ascent, m.ascender), -own(set.descent, -m.descender));
            font = font.with_metrics(FontMetrics {
                ascender,
                descender,
                line_height: ascender - descender + gap,
                ..m
            });
        }
        let glyphs = GlyphFont::new(f.data.clone(), f.index, axes, bold, scale)
            .lowered(emoji::lowered(&f.family, f.system))
            .colored(palette.cloned());
        self.glyphs.push(glyphs);
        self.fonts.push(font);
        self.ranges.push(f.ranges.clone());
        self.own_way.push(f.ranges.is_some());
        self.instance_of.push((face, weight));
        id
    }

    /// Ascender, descender (positive, below the baseline) and line height, in em.
    pub fn metrics(&self, font: FontId) -> (f32, f32, f32) {
        let m = self.fonts[font.0 as usize].metrics();
        (m.ascender as f32, -m.descender as f32, m.line_height as f32)
    }

    /// Where a font's underline goes and how thick it is, in em: its center above the baseline (negative,
    /// below it) and its thickness, from the font's `post` table.
    pub fn underline(&self, font: FontId) -> (f32, f32) {
        let m = self.fonts[font.0 as usize].metrics();
        (m.underline_y as f32, m.underline_thickness as f32)
    }
}
