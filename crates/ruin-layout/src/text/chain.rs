//! What text falls back to after its own font: the families after it in its list, then the built-in font at the weight,
//! slant and size the text asks for.

use super::*;
use crate::style::computed::FontPalette;

/// A font and what comes after it for the characters it lacks. Text whose list goes on otherwise has a font of its own,
/// so that a [`FontId`] says all of it.
pub(super) struct Chain {
    font: FontId,
    /// The font it's drawn as, which `font` is another of.
    base: FontId,
    /// The families after it in the list.
    families: Box<[Arc<str>]>,
    wanted: tuned::Wanted,
    details: Option<Arc<FontDetails>>,
    /// How many of `families` were looked in for a character, as text came to need them: installed ones are read then.
    /// One more is the built-in font.
    tried: usize,
}

impl TextEngine {
    /// `base`, the font of `face` chosen from the family `families` start with, as the font of text that goes on to the
    /// others.
    pub(super) fn chained(
        &mut self,
        base: FontId,
        face: usize,
        families: &[Arc<str>],
        wanted: tuned::Wanted,
        details: Option<&Arc<FontDetails>>,
    ) -> FontId {
        let rest = families.get(1..).unwrap_or(&[]);
        if !self.goes_on(face, rest, wanted, details) {
            return base;
        }
        let same =
            |c: &&Chain| c.base == base && c.wanted == wanted && *c.families == *rest && c.details.as_ref() == details;
        if let Some(c) = self.chains.iter().find(same) {
            return c.font;
        }
        let font = self.copy_of(base);
        self.own_way[font.0 as usize] = self.own_way[base.0 as usize];
        if let Some(alike) = self.segments.get(&base) {
            self.segments.insert(font, alike.clone());
        }
        self.chain_of.insert(font, self.chains.len());
        self.chains.push(Chain {
            font,
            base,
            families: rest.into(),
            wanted,
            details: details.cloned(),
            tried: 0,
        });
        font
    }

    /// Whether anything comes after `face` but the built-in font as it is for any text.
    fn goes_on(
        &self,
        face: usize,
        rest: &[Arc<str>],
        wanted: tuned::Wanted,
        details: Option<&Arc<FontDetails>>,
    ) -> bool {
        if self.cells.is_some() {
            return false;
        }
        let brought = |f: &Arc<str>| {
            self.registered_face(f.trim(), wanted)
                .is_some_and(|i| i != face && !self.is_builtin(i))
        };
        let plain = self.is_builtin(face)
            || wanted.weight == 400 && self.builtin_face(wanted).is_none_or(|f| f == self.builtin);
        !plain
            || details.is_some_and(|d| d.size_adjust.is_some() || d.palette != FontPalette::Normal)
            || rest.iter().any(|f| self.system_fonts || brought(f))
    }

    /// Looks for the characters of `text` the fonts `ids` lack in what comes after them, so far as it takes to find
    /// them.
    pub(super) fn follow_chains(&mut self, text: &str, ids: &[FontId]) {
        if self.chains.is_empty() {
            return;
        }
        for &font in ids {
            let Some(&k) = self.chain_of.get(&font) else { continue };
            if self.chains[k].tried > self.chains[k].families.len() {
                continue;
            }
            let mut missing = self.missing(text, &[font], None);
            self.extend_chain(font, k, &mut missing);
        }
    }

    /// The first available font supplies the line strut and relative units (CSS Fonts 4).
    /// A subset excluding SPACE can still draw its own letters, so keep the run's font.
    pub(crate) fn first_available(&mut self, font: FontId) -> FontId {
        if !matches!(self.ranges.get(font.0 as usize), Some(Some(_))) || self.draws(font, ' ') {
            return font;
        }
        let space = |this: &Self| this.segments_of(font).iter().copied().find(|&f| this.draws(f, ' '));
        if let Some(f) = space(self) {
            return f;
        }
        if let Some(&k) = self.chain_of.get(&font) {
            self.extend_chain(font, k, &mut vec![' ']);
        }
        space(self).unwrap_or_else(|| self.instance(self.builtin, 400))
    }

    fn extend_chain(&mut self, font: FontId, k: usize, missing: &mut Vec<char>) {
        while !missing.is_empty() && self.chains[k].tried <= self.chains[k].families.len() {
            let chain = &mut self.chains[k];
            let (family, wanted) = (chain.families.get(chain.tried).cloned(), chain.wanted);
            let details = chain.details.clone().unwrap_or_default();
            chain.tried += 1;
            let face = match family {
                Some(f) => self.face_of(f.trim(), wanted),
                None => self.builtin_face(wanted),
            };
            let Some(face) = face else { continue };
            let mut fonts = self.segments_of(font).to_vec();
            for f in self.faces_alike(face) {
                let (found, _) = self.tuned(f, wanted, &details, None);
                if !fonts.contains(&found) {
                    missing.retain(|&c| !self.draws(found, c));
                    fonts.push(found);
                }
            }
            self.segments.insert(font, fonts.into());
        }
    }

    /// The font `font` is drawn as, whatever comes after it.
    #[cfg(test)]
    pub(super) fn drawn_as(&self, font: FontId) -> FontId {
        self.chain_of.get(&font).map_or(font, |&k| self.chains[k].base)
    }

    /// Starts every chain over, when the fonts there are have changed.
    pub(super) fn restart_chains(&mut self) {
        for k in 0..self.chains.len() {
            let chain = &mut self.chains[k];
            chain.tried = 0;
            let (font, base) = (chain.font, chain.base);
            match self.segments.get(&base).cloned() {
                Some(alike) => self.segments.insert(font, alike),
                None => self.segments.remove(&font),
            };
        }
    }

    /// `found`, a font for characters nothing in `font`'s list has, at the size and in the colors `font`'s text has it in
    /// (`font-size-adjust` and `font-palette`).
    pub(super) fn adjusted_like(&mut self, font: FontId, found: FontId) -> FontId {
        let details = self
            .chain_of
            .get(&font)
            .and_then(|&k| self.chains[k].details.as_ref())
            .filter(|d| d.size_adjust.is_some() || d.palette != FontPalette::Normal);
        let Some(details) = details else { return found };
        let mut shared = FontDetails::default();
        shared.size_adjust = details.size_adjust;
        shared.palette = details.palette.clone();
        shared.rules = details.rules.clone();
        let (face, weight) = self.instance_of[found.0 as usize];
        let wanted = tuned::Wanted {
            weight,
            ..tuned::Wanted::REGULAR
        };
        self.tuned(face, wanted, &shared, None).0
    }

    /// The characters of `text` that show and that neither `ids`, their families' other faces nor `last` has.
    pub(super) fn missing(&self, text: &str, ids: &[FontId], last: Option<FontId>) -> Vec<char> {
        let mut missing: Vec<char> = Vec::new();
        for c in text.chars() {
            if c.is_control() || c.is_whitespace() || invisible(c) || missing.contains(&c) {
                continue;
            }
            if !ids
                .iter()
                .flat_map(|&f| std::iter::once(f).chain(self.segments_of(f).iter().copied()))
                .chain(last)
                .any(|f| self.draws(f, c))
            {
                missing.push(c);
            }
        }
        missing
    }
}
