//! Fonts: registered and system faces, choosing one for a family, fallbacks, instances and metrics.

use super::*;
use crate::style::ComputedStyle;
use crate::style::computed::{FontControls, FontSizeAdjust};

/// The size installed fonts that draw each size its own way are drawn for where the size of their text isn't known, as
/// for those that stand in for a character: the body text of a phone's apps. Such a font may start out drawn for headings, as Apple's do, whose thin strokes are lost in text.
pub(super) const OPTICAL_SIZE: f32 = 17.0;

impl TextEngine {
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
        self.add_face_with(family, data, info, ranges, &FaceSettings::default())
    }

    /// [`TextEngine::add_face_for`], drawn as `settings` say: the rest of an `@font-face` rule's descriptors.
    pub fn add_face_with(
        &mut self,
        family: &str,
        mut data: Vec<u8>,
        info: FaceInfo,
        ranges: &[(u32, u32)],
        settings: &FaceSettings,
    ) -> Option<usize> {
        if settings.ascent.is_some() || settings.descent.is_some() || settings.line_gap.is_some() {
            patch::metrics(&mut data, settings.ascent, settings.descent, settings.line_gap);
        }
        if let Some(scale) = settings.size_adjust {
            patch::scale(&mut data, scale);
        }
        let data = Arc::new(data);
        // Check it parses before keeping it.
        ShapingFont::new(u32::MAX, data.clone(), 0)?;
        let ranges = (!ranges.is_empty()).then(|| {
            let mut r: Vec<(u32, u32)> = ranges.iter().map(|&(a, b)| (a.min(b), a.max(b))).collect();
            r.sort_unstable();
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
        self.push_face(Face {
            ranges,
            settings: settings.clone(),
            ..Face::new(family, data, 0, info)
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
        let added = |face: &Face| face.family.is_empty() && Arc::ptr_eq(&face.data, &font.data);
        if self.faces.iter().any(added) || ShapingFont::new(u32::MAX, font.data.clone(), 0).is_none() {
            return false;
        }
        self.push_face(Face::new("", font.data.clone(), 0, font.info));
        let font = self.instance(self.faces.len() - 1, 400);
        self.added_fallbacks.push(font);
        // What was shaped may have had characters no font had.
        self.forget_shaped();
        true
    }

    fn push_face(&mut self, face: Face) {
        self.sized |= face.traits.axis(b"opsz").is_some();
        self.faces.push(face);
    }

    /// Whether characters no font of a run has are looked for in fallback fonts: the host's, or the platform's.
    pub(crate) fn falls_back(&self) -> bool {
        self.system_fonts || !self.added_fallbacks.is_empty()
    }

    /// Lets go of every shaped paragraph, when what fonts are chosen or fall back has changed.
    pub(super) fn forget_shaped(&mut self) {
        self.chosen.clear();
        // What a list has may be otherwise now, but its number stays.
        self.later.iter_mut().for_each(families::Later::forget);
        self.shaped.clear();
        self.entries.clear();
        self.marks.clear();
        self.free_entries.clear();
        self.emoji_fonts = None;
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
    pub fn set_system_fonts(&mut self, on: bool) {
        if self.system_fonts == on {
            return;
        }
        self.system_fonts = on;
        // What was chosen and shaped may change.
        self.forget_shaped();
    }

    /// Whether installed fonts are used: see [`TextEngine::set_system_fonts`].
    pub fn system_fonts(&self) -> bool {
        self.system_fonts
    }

    /// The font for the first family in `families` that's registered (generic names fall back to the built-in),
    /// at the nearest weight, italic if asked and available.
    pub fn choose(&mut self, families: &[Arc<str>], weight: u16, italic: bool) -> FontChoice {
        self.choose_as(families, &FontAsk::plain(weight, italic))
    }

    /// The font text of `style` is drawn in: [`TextEngine::choose`] with all it says of its font, a variable font's
    /// axes and size among it.
    pub fn choose_for(&mut self, style: &ComputedStyle) -> FontChoice {
        let ask = FontAsk::of(style);
        let choice = self.choose_as(&style.font_family, &ask);
        if !matches!(ask.controls.size_adjust, FontSizeAdjust::To(..)) || !self.sized {
            return choice;
        }
        // The size it's drawn at is what a font with an axis for it is drawn for, and known once there's a font.
        let size = Some(self.drawn_size(choice.font, style));
        self.choose_as(&style.font_family, &FontAsk { size, ..ask })
    }

    /// [`TextEngine::choose`] with all a style may ask of a font.
    pub fn choose_as(&mut self, families: &[Arc<str>], ask: &FontAsk<'_>) -> FontChoice {
        let same = |k: &[Arc<str>]| {
            k.len() == families.len() && k.iter().zip(families).all(|(a, b)| Arc::ptr_eq(a, b) || a == b)
        };
        // Sizes choose apart where a font is drawn for its size, or thickened as it needs at it.
        let size = match ask.size {
            Some(s) if self.sized => 1 + s.round() as u32,
            Some(s) if ask.weight >= axes::BOLD => u32::from(axes::bolder(s)),
            _ => 0,
        };
        if let Some(c) = self.chosen.iter().rev().find(|c| {
            c.weight == ask.weight
                && c.style == ask.style
                && c.size == size
                && same(&c.families)
                && c.controls == *ask.controls
        }) {
            return c.choice;
        }
        let choice = self.choose_uncached(families, ask);
        if self.chosen.len() == CHOSEN_KEPT {
            self.chosen.remove(0);
        }
        self.chosen.push(Chosen {
            families: families.into(),
            weight: ask.weight,
            style: ask.style,
            size,
            controls: ask.controls.clone(),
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
                || self.registered_face(f, Want::plain(400, false)).is_some()
                || (self.system_fonts && self.system_face(f, Want::plain(400, false)).is_some())
        })
    }

    pub(crate) fn choose_uncached(&mut self, families: &[Arc<str>], ask: &FontAsk<'_>) -> FontChoice {
        let want = ask.want();
        #[cfg(feature = "math")]
        if families
            .iter()
            .any(|f| f.trim().eq_ignore_ascii_case(math::MATH_FAMILY))
        {
            self.add_math_face();
        }
        // The first that's for spaces, or else the first there is.
        let mut first = None;
        for (i, family) in families.iter().enumerate() {
            let Some(face) = self.face_for(family.trim(), want) else {
                continue;
            };
            let mut choice = self.font_of(face, ask);
            if self.for_spaces(choice.font) {
                choice.later = self.later(choice.font, families, i, first.is_some(), ask);
                return choice;
            }
            first = first.or(Some((choice, i)));
        }
        let (mut choice, place) = first.unwrap_or_else(|| {
            let face = self.registered_face("inter", want).unwrap_or(self.builtin);
            (self.font_of(face, ask), families.len())
        });
        choice.later = self.later(choice.font, families, place, false, ask);
        choice
    }

    /// The face of `family` nearest what's wanted, where there's any.
    pub(super) fn face_for(&mut self, family: &str, want: Want) -> Option<usize> {
        if self.system_fonts {
            self.registered_face(family, want)
                .or_else(|| self.system_face(family, want))
        } else {
            self.best_face(family, want)
        }
    }

    /// Face `face` as `ask` asks for it, one font with those of its family alike to it.
    pub(super) fn font_of(&mut self, face: usize, ask: &FontAsk<'_>) -> FontChoice {
        let (weight, look, synthetic_italic) = self.faces[face].look(ask);
        let look = self.look(look);
        // The faces of its family alike to it, newest first, if any draws only some characters: one font.
        let chosen = &self.faces[face];
        let alike: Vec<usize> = if self.faces.iter().any(|f| f.ranges.is_some()) {
            (0..self.faces.len())
                .rev()
                .filter(|&i| self.faces[i].alike(chosen))
                .collect()
        } else {
            Vec::new()
        };
        if alike.len() > 1 || chosen.ranges.is_some() {
            // Each at its own look: they're different files, whose axes may differ.
            let mut alike = alike.iter().map(|&f| {
                let (weight, look, _) = self.faces[f].look(ask);
                let look = self.look(look);
                self.instance_at(f, weight, look)
            });
            let font = alike.next().expect("the chosen face is alike to itself");
            let rest: Vec<FontId> = alike.collect();
            self.own_way[font.0 as usize] = true;
            if !rest.is_empty() {
                self.segments.insert(font, rest.into());
            }
            return FontChoice {
                font,
                synthetic_italic,
                later: LaterFonts::default(),
            };
        }
        FontChoice {
            font: self.instance_at(face, weight, look),
            synthetic_italic,
            later: LaterFonts::default(),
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
    pub(crate) fn best_face(&self, family: &str, want: Want) -> Option<usize> {
        let generic = GENERIC.iter().any(|g| g.eq_ignore_ascii_case(family));
        let family = if generic && self.registered_face(family, want).is_none() {
            "inter"
        } else {
            family
        };
        self.registered_face(family, want)
    }

    /// The best face of `family` the engine has, by width, style and then weight: added or built in, or, when it has
    /// none of those and installed fonts are used, installed. As a page's own fonts hide a browser's installed
    /// ones of the same name, a family the host added faces to is those faces alone.
    pub(crate) fn registered_face(&self, family: &str, want: Want) -> Option<usize> {
        let best = |system: bool| {
            self.faces
                .iter()
                .enumerate()
                .filter(|(_, f)| f.system == system && !f.family.is_empty() && f.family.eq_ignore_ascii_case(family))
                .min_by_key(|(_, f)| want.distance(f))
                .map(|(i, _)| i)
        };
        best(false).or_else(|| if self.system_fonts { best(true) } else { None })
    }

    /// The best installed face of `family`, or of the platform's fonts for it when it's a generic family.
    pub(crate) fn system_face(&mut self, family: &str, want: Want) -> Option<usize> {
        let family = family.to_lowercase();
        let names = match platform_families(&family) {
            Some(names) => names,
            None => &[family.as_str()][..],
        };
        names
            .iter()
            .find_map(|name| self.load_system(name).then(|| self.registered_face(name, want))?)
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
                    let Ok(bytes) = std::fs::read(&face.path) else { continue };
                    let data = Arc::new(bytes);
                    files.push((&face.path, data.clone()));
                    data
                }
            };
            if ShapingFont::new(u32::MAX, data.clone(), face.index).is_none() {
                continue;
            }
            self.push_face(Face {
                system: true,
                ..Face::new(family, data, face.index, face.info)
            });
            found = true;
        }
        self.looked_up.insert(family.to_string(), found);
        found
    }

    /// The fallback fonts that have characters of `text` no font in `ids` nor the built-in has: the host's, then
    /// with installed fonts the platform's, in its order, loading more of them as needed. Empty when every
    /// character is covered.
    pub(crate) fn fallbacks_for(&mut self, text: &str, ids: &[FontId]) -> Vec<FontId> {
        let builtin = self.instance(self.builtin, 400);
        let mut missing: Vec<char> = Vec::new();
        for c in text.chars() {
            if c.is_control() || c.is_whitespace() || invisible(c) || missing.contains(&c) {
                continue;
            }
            if !ids
                .iter()
                .flat_map(|&f| std::iter::once(f).chain(self.segments_of(f).iter().copied()))
                .chain([builtin])
                .any(|f| self.draws(f, c))
            {
                missing.push(c);
            }
        }
        let mut extra = Vec::new();
        let mut i = 0;
        let added = self.added_fallbacks.len();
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

    /// `extra`, fallbacks [`TextEngine::fallbacks_for`] found, for text in `font`: the host's at its weight.
    pub(crate) fn fallbacks_at_weight_of(&mut self, font: FontId, extra: &[FontId], out: &mut Vec<FontId>) {
        let weight = self.instance_of[font.0 as usize].1;
        out.clear();
        for &e in extra {
            let (face, at) = self.instance_of[e.0 as usize];
            let weighted =
                at != weight && self.faces[face].info.variable_weight.is_some() && self.added_fallbacks.contains(&e);
            out.push(if weighted { self.instance(face, weight) } else { e });
        }
    }

    /// Loads the next of the platform's fallback fonts that's installed.
    pub(crate) fn next_fallback(&mut self) -> Option<FontId> {
        let families = fallback_families();
        while let Some(name) = families.get(self.fallbacks_tried) {
            self.fallbacks_tried += 1;
            if self.load_system(name)
                && let Some(face) = self.registered_face(name, Want::plain(400, false))
            {
                let font = self.instance(face, 400);
                self.fallback_fonts.push(font);
                return Some(font);
            }
        }
        None
    }

    /// Face `face` at `weight`, with nothing else asked of it.
    pub(crate) fn instance(&mut self, face: usize, weight: u16) -> FontId {
        let f = &self.faces[face];
        let look = if f.system && f.traits.axis(b"opsz").is_some() {
            let (_, look, _) = f.look(&FontAsk::plain(400, f.info.italic));
            self.look(look)
        } else {
            0
        };
        self.instance_at(face, weight, look)
    }

    /// The place of `look` among the engine's.
    pub(super) fn look(&mut self, look: Look) -> u32 {
        let known = self.looks.iter().position(|l| *l == look);
        known.unwrap_or_else(|| {
            self.looks.push(look);
            self.looks.len() - 1
        }) as u32
    }

    pub(super) fn instance_at(&mut self, face: usize, weight: u16, look: u32) -> FontId {
        if let Some(&id) = self.instances.get(&(face, weight, look)) {
            return id;
        }
        let id = FontId(self.fonts.len() as u32);
        let f = &self.faces[face];
        let drawn = &self.looks[look as usize];
        let mut font = ShapingFont::new(id.0, f.data.clone(), f.index).expect("checked when added");
        let mut axes: Vec<([u8; 4], f32)> = drawn.axes().collect();
        if f.info.variable_weight.is_some() && !axes.iter().any(|(tag, _)| tag == b"wght") {
            axes.push((*b"wght", f32::from(weight)));
        }
        if !axes.is_empty() {
            let named: Vec<(&str, f32)> = axes
                .iter()
                .filter_map(|(tag, v)| Some((std::str::from_utf8(tag).ok()?, *v)))
                .collect();
            font = font.with_variations(id.0, &named);
        }
        let lowered = emoji::lowered(&f.family, f.system);
        let glyphs = GlyphFont::new(f.data.clone(), f.index, axes, drawn).lowered(lowered);
        self.glyphs.push(glyphs);
        self.fonts.push(font);
        self.ranges.push(f.ranges.clone());
        self.own_way.push(f.ranges.is_some());
        self.instances.insert((face, weight, look), id);
        self.instance_of.push((face, weight));
        id
    }

    /// The feature settings an `@font-face` rule gives `font`, under its text's own.
    pub fn face_features(&self, font: FontId) -> &[([u8; 4], u32)] {
        let (face, _) = self.instance_of[font.0 as usize];
        self.faces[face].settings.features.as_deref().unwrap_or_default()
    }

    /// The language `font` shapes text of `controls` in, as HarfBuzz reads one: what `font-language-override` or the
    /// font's `@font-face` rule says, or the text's own. `None` where the font has nothing for it, so that its text is
    /// shaped as text of no language is.
    pub(crate) fn language(&self, font: FontId, controls: &FontControls) -> Option<Arc<str>> {
        let (face, _) = self.instance_of[font.0 as usize];
        let face = &self.faces[face];
        let has = |tag: &[u8; 4]| face.traits.languages.binary_search(tag).is_ok();
        if let Some(tag) = controls.language_override.or(face.settings.language) {
            return has(&tag).then(|| format!("x-hbot-{:08x}", u32::from_be_bytes(tag)).into());
        }
        let language = controls.language.as_ref()?;
        let tell = !face.traits.languages.is_empty() && usual(language).is_none_or(has);
        tell.then(|| language.clone())
    }

    /// The family `font` is of, as it was added or installed.
    pub fn family(&self, font: FontId) -> &str {
        let (face, _) = self.instance_of[font.0 as usize];
        &self.faces[face].family
    }

    /// The axes of the fonts text of `style` may be drawn in, by their names, with the least and most each goes to: of
    /// every family of its list that's here, or of the font it has instead.
    #[doc(hidden)]
    pub fn list_axes(&mut self, style: &ComputedStyle) -> Vec<([u8; 4], [f32; 2])> {
        let ask = FontAsk::of(style);
        let mut fonts = vec![self.choose_as(&style.font_family, &ask).font];
        for family in style.font_family.iter() {
            let family = std::slice::from_ref(family);
            if self.has_family(family) {
                fonts.push(self.choose_as(family, &ask).font);
            }
        }
        let mut axes: Vec<([u8; 4], [f32; 2])> = Vec::new();
        for font in fonts {
            let (face, _) = self.instance_of[font.0 as usize];
            for a in &self.faces[face].traits.axes {
                if axes.iter().all(|&(tag, _)| tag != a.tag) {
                    axes.push((a.tag, [a.min, a.max]));
                }
            }
        }
        axes
    }

    /// Whether `font` has substitution feature `tag`, in any script.
    pub fn has_feature(&self, font: FontId, tag: &[u8; 4]) -> bool {
        let (face, _) = self.instance_of[font.0 as usize];
        self.faces[face].traits.has_feature(tag)
    }

    /// The size text of `style` is drawn at in `font`, the one it chooses: its `font-size`, or what makes the metric
    /// its `font-size-adjust` names the share of that it asks for.
    pub fn drawn_size(&mut self, font: FontId, style: &ComputedStyle) -> f32 {
        let FontSizeAdjust::To(metric, share) = style.font_controls().size_adjust else {
            return style.font_size;
        };
        let has = self.metric(font, metric);
        if has > 0.0 {
            style.font_size * share / has
        } else {
            style.font_size
        }
    }

    /// How far on a line goes after `c` alone in `font`, in em; `None` where it hasn't got it.
    pub(super) fn advance(&mut self, font: FontId, c: char) -> Option<f32> {
        let face = &self.fonts[font.0 as usize];
        face.glyph(c)?;
        Some(self.shaper.shape_line(face, c.encode_utf8(&mut [0; 4])).width)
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

/// The one OpenType language system of text in `language`, for those most text is in, which few fonts have anything for.
/// HarfBuzz knows every language's; this only spares fonts that others are in from being asked.
fn usual(language: &str) -> Option<&'static [u8; 4]> {
    let mut parts = language.split(['-', '_']);
    let first = parts.next()?;
    // A region changes none of these. Anything more might.
    if parts.next().is_some_and(|region| region.len() != 2) || parts.next().is_some() {
        return None;
    }
    let of: [(&str, &[u8; 4]); 12] = [
        ("en", b"ENG "),
        ("es", b"ESP "),
        ("fr", b"FRA "),
        ("de", b"DEU "),
        ("it", b"ITA "),
        ("pt", b"PTG "),
        ("ru", b"RUS "),
        ("pl", b"PLK "),
        ("nl", b"NLD "),
        ("sv", b"SVE "),
        ("ar", b"ARA "),
        ("ja", b"JAN "),
    ];
    of.iter().find(|(l, _)| l.eq_ignore_ascii_case(first)).map(|(_, t)| *t)
}
