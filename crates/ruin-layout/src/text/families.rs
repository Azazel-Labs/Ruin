//! The rest of a `font-family` list: characters the first font of it lacks are drawn in the next that has them, before
//! any font the list doesn't name (CSS Fonts 4 §5.3), each at the size `font-size-adjust` gives it.
//!
//! The font of a run is the first available one of its list: the first that's for spaces, which lines are set by. A web
//! font for a few characters (`unicode-range`) may come before it, and draws those.

use super::*;
use crate::layout::is_mark;
use crate::style::computed::{FontMetric, FontPalette, FontSizeAdjust};
use smallvec::SmallVec;

/// What text is drawn in where its font lacks a character: the other families its style names. The default is none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LaterFonts(u16);

/// Set in a [`LaterFonts`] that has fonts before the run's own, which some of its characters may be in.
const BEFORE: u16 = 0x8000;

impl LaterFonts {
    fn at(self) -> Option<usize> {
        usize::from(self.0 & !BEFORE).checked_sub(1)
    }

    /// Whether another font than a run's own may draw a character that has: one named before it.
    pub(super) fn any_before(self) -> bool {
        self.0 & BEFORE != 0
    }
}

/// A list of [`LaterFonts`], and what's asked of its fonts.
pub(super) struct Later {
    /// The font of the text, and the family's place in the list.
    first: FontId,
    families: Box<[Arc<str>]>,
    place: usize,
    /// Whether an earlier family has a font.
    before: bool,
    weight: u16,
    style: FontStyle,
    size: Option<f32>,
    controls: FontControls,
    /// Looked for once a character isn't in the first font: installed ones are read from their files then.
    fonts: Option<Named>,
}

/// The fonts of a list, but for the text's own.
#[derive(Clone, Default)]
struct Named {
    before: Arc<[FontId]>,
    after: Arc<[FontId]>,
}

impl Later {
    pub fn forget(&mut self) {
        self.fonts = None;
    }
}

impl TextEngine {
    /// The rest of a list of `families`, asked for `ask`, whose font is `first`, of the family at `place`: those after it,
    /// and where `before` those before it.
    pub(super) fn later(
        &mut self,
        first: FontId,
        families: &[Arc<str>],
        place: usize,
        before: bool,
        ask: &FontAsk<'_>,
    ) -> LaterFonts {
        // Fonts it doesn't name are drawn by these too.
        let kept = ask.controls.size_adjust != FontSizeAdjust::None || ask.controls.palette != FontPalette::Normal;
        let after = families.get(place + 1..).unwrap_or_default();
        if !kept && !before {
            // Usually there's nothing to look in but the built-in font, which every character is looked for in anyway.
            let builtin =
                |e: &TextEngine, f: &Arc<str>| e.best_face(f.trim(), ask.want()).is_none_or(|face| face == e.builtin);
            if after.is_empty() || !self.system_fonts && after.iter().all(|f| builtin(self, f)) {
                return LaterFonts::default();
            }
        }
        // As near as tells: a size that animates has a few lists, not one a frame.
        let size = match ask.size {
            Some(s) if self.sized => Some(s.round()),
            Some(s) if ask.weight >= axes::BOLD => Some(axes::bolder_from(s)),
            _ => None,
        };
        let known = self.later.iter().position(|l| {
            l.first == first
                && *l.families == *families
                && l.place == place
                && l.before == before
                && l.weight == ask.weight
                && l.style == ask.style
                && l.size == size
                && l.controls == *ask.controls
        });
        if known.is_none() && self.later.len() + 1 == usize::from(BEFORE) {
            return LaterFonts::default();
        }
        let at = known.unwrap_or_else(|| {
            self.later.push(Later {
                first,
                families: families.into(),
                place,
                before,
                weight: ask.weight,
                style: ask.style,
                size,
                controls: ask.controls.clone(),
                fonts: None,
            });
            self.later.len() - 1
        });
        LaterFonts((at as u16 + 1) | if before { BEFORE } else { 0 })
    }

    /// The fonts `later` is of, in order, each with the rest of its family's alike to it.
    fn named(&mut self, later: LaterFonts) -> Named {
        let Some(at) = later.at() else {
            return Named::default();
        };
        if let Some(fonts) = &self.later[at].fonts {
            return fonts.clone();
        }
        let l = &self.later[at];
        let (first, families, controls) = (l.first, l.families.clone(), l.controls.clone());
        let (place, from) = (l.place, if l.before { 0 } else { l.place });
        let mut ask = FontAsk {
            weight: l.weight,
            style: l.style,
            size: l.size,
            controls: &controls,
        };
        let size = ask.size;
        let mut lists = [Vec::new(), Vec::new()];
        for (i, family) in families.iter().enumerate().skip(from).filter(|&(i, _)| i != place) {
            ask.size = size;
            let Some(face) = self.face_for(family.trim(), ask.want()) else {
                continue;
            };
            let mut font = self.font_of(face, &ask).font;
            if self.sized && size.is_some() && controls.size_adjust != FontSizeAdjust::None {
                ask.size = size.map(|s| s * self.adjusted(controls.size_adjust, first, font));
                font = self.font_of(face, &ask).font;
            }
            if font != first && !lists.iter().any(|l| l.contains(&font)) {
                lists[usize::from(i > place)].push(font);
            }
        }
        let [before, after] = lists;
        let fonts = Named {
            before: before.into(),
            after: after.into(),
        };
        self.later[at].fonts = Some(fonts.clone());
        fonts
    }

    /// How big `font` is drawn next to `first`, the font of its text, for a metric of both to be as big.
    fn adjusted(&mut self, adjust: FontSizeAdjust, first: FontId, font: FontId) -> f32 {
        let (FontSizeAdjust::To(metric, _) | FontSizeAdjust::FromFont(metric)) = adjust else {
            return 1.0;
        };
        let (a, b) = (self.metric(first, metric), self.metric(font, metric));
        if a > 0.0 && b > 0.0 { a / b } else { 1.0 }
    }

    /// `metric` of `font`, in em.
    pub(super) fn metric(&mut self, font: FontId, metric: FontMetric) -> f32 {
        match metric {
            FontMetric::ExHeight => self.font_edges(font).x_height,
            FontMetric::CapHeight => self.font_edges(font).cap_height,
            FontMetric::ChWidth => self.advance(font, '0').unwrap_or(0.5),
            FontMetric::IcWidth => self.advance(font, '水').unwrap_or(1.0),
            FontMetric::IcHeight => 1.0,
        }
    }

    /// The fonts text in `font` names, in order, those of a family alike to each other together.
    pub(super) fn named_fonts(&mut self, font: FontId, later: LaterFonts) -> Vec<FontId> {
        let Named { before, after } = self.named(later);
        let named = before.iter().chain([&font]).chain(after.iter());
        named
            .flat_map(|&f| std::iter::once(f).chain(self.segments_of(f).iter().copied()))
            .collect()
    }

    /// `font`, one text with `later` doesn't name, in the palette the text asks for.
    pub(super) fn in_palette(&mut self, font: FontId, later: LaterFonts) -> FontId {
        let Some(at) = later.at() else { return font };
        let (face, weight) = self.instance_of[font.0 as usize];
        let (palette, colors) = self.faces[face].palette(&self.later[at].controls.palette);
        if (palette, &colors) == (0, &None) {
            return font;
        }
        let look = self.look(Look {
            palette,
            colors,
            ..Look::default()
        });
        self.instance_at(face, weight, look)
    }

    /// Whether `font` is for spaces, as far as its `@font-face` rule says, so lines may be set by it.
    pub(super) fn for_spaces(&self, font: FontId) -> bool {
        let is = |f: &FontId| in_ranges(&self.ranges[f.0 as usize], ' ');
        is(&font) || self.segments_of(font).iter().any(is)
    }

    /// Whether `font`, or another of its family's alike to it, draws `c`.
    pub(super) fn family_draws(&self, font: FontId, c: char) -> bool {
        self.draws(font, c) || self.segments_of(font).iter().any(|&f| self.draws(f, c))
    }

    /// Splits `spans` of `text` where a character isn't in its run's font but in one of the later families', which it's
    /// drawn in: a span of its own, in a font added to those `ids` lists.
    pub(super) fn split_families(
        &mut self,
        text: &str,
        runs: &[TextRun],
        ids: &mut Vec<FontId>,
        spans: &mut Vec<Span>,
    ) {
        if runs.iter().all(|r| r.later == LaterFonts::default()) {
            return;
        }
        profiling::scope!("ruin later families");
        let mut at = 0;
        while at < spans.len() {
            let span = &spans[at];
            let run = &runs[runs
                .partition_point(|r| r.range.end <= span.range.start)
                .min(runs.len() - 1)];
            // One in another font is an emoji's.
            if run.later == LaterFonts::default() || span.inline_box.is_some() || ids[span.fonts] != run.font {
                at += 1;
                continue;
            }
            let pieces = self.pieces(&text[span.range.clone()], run.font, run.later);
            if let [(_, None)] | [] = pieces[..] {
                at += 1;
                continue;
            }
            let adjust = run
                .later
                .at()
                .map_or(FontSizeAdjust::None, |l| self.later[l].controls.size_adjust);
            let whole = spans[at].clone();
            let count = pieces.len();
            let mut from = whole.range.start;
            let mut made = Vec::with_capacity(count);
            for (i, (end, font)) in pieces.into_iter().enumerate() {
                let end = whole.range.start + end;
                let mut piece = Span {
                    range: from..end,
                    edges: [
                        if i == 0 { whole.edges[0] } else { 0.0 },
                        if i + 1 == count { whole.edges[1] } else { 0.0 },
                    ],
                    ..whole.clone()
                };
                if let Some(font) = font {
                    piece.fonts = ids.iter().position(|&f| f == font).unwrap_or_else(|| {
                        ids.push(font);
                        ids.len() - 1
                    });
                    piece.size *= self.adjusted(adjust, run.font, font);
                    // A `normal` line holds each font drawn, as browsers have it; one that's set is around the first.
                    if piece.line_height.is_none()
                        && let Some(own) = &mut piece.line_box
                    {
                        let b = line_box(&self.fonts[font.0 as usize], piece.size, None);
                        *own = LineStrut {
                            above: own.above.max(b.above),
                            below: own.below.max(b.below),
                        };
                    }
                }
                from = end;
                made.push(piece);
            }
            spans.splice(at..=at, made);
            at += count;
        }
    }

    /// `text` in pieces of one font each: where each ends, and its font, `None` for `first` and for what none of `later`
    /// has.
    fn pieces(&mut self, text: &str, first: FontId, later: LaterFonts) -> SmallVec<[(usize, Option<FontId>); 4]> {
        let mut pieces: SmallVec<[(usize, Option<FontId>); 4]> = SmallVec::new();
        for (i, c) in text.char_indices() {
            let now = pieces.last().map(|p| p.1);
            let font = match now {
                Some(f) if c.is_control() || invisible(c) => f,
                // A mark stays with its letter where the letter's font has it.
                Some(f) if is_mark(c) && self.family_draws(f.unwrap_or(first), c) => f,
                _ if c.is_control() => None,
                _ => self.named_with(later, first, c),
            };
            let end = i + c.len_utf8();
            match pieces.last_mut() {
                Some(p) if p.1 == font => p.0 = end,
                _ => pieces.push((end, font)),
            }
        }
        pieces
    }

    /// The font of `later` that draws `c`: `None` when it's `first`, the text's own, or none. Where sizes are adjusted it's
    /// a font the list doesn't name too, as it's drawn at a size of its own.
    fn named_with(&mut self, later: LaterFonts, first: FontId, c: char) -> Option<FontId> {
        if !later.any_before() && self.family_draws(first, c) {
            return None;
        }
        let fonts = self.named(later);
        let with = |fonts: &[FontId]| fonts.iter().copied().find(|&f| self.family_draws(f, c));
        if let Some(f) = with(&fonts.before) {
            return Some(f);
        }
        if self.family_draws(first, c) {
            return None;
        }
        if let Some(f) = with(&fonts.after) {
            return Some(f);
        }
        let at = later.at()?;
        if self.later[at].controls.size_adjust == FontSizeAdjust::None {
            return None;
        }
        let builtin = self.instance(self.builtin, 400);
        if self.draws(builtin, c) {
            return Some(builtin);
        }
        let mut fallbacks = Vec::new();
        let extra = self.fallbacks_for(c.encode_utf8(&mut [0; 4]), &[]);
        self.fallbacks_at_weight_of(self.later[at].first, &extra, &mut fallbacks);
        fallbacks.first().copied()
    }
}
