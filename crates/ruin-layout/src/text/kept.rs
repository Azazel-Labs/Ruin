//! What the text engine keeps of paragraphs it laid out: each shaped once, and the key it's found by.

use super::*;

/// A paragraph shaped once, kept for laying it out again.
///
/// There's one for every paragraph laid out, so it's kept small (192 bytes): its line height and min-content width
/// are kept with sentinels rather than as `Option`s, and its wrapped layouts, which most paragraphs never have,
/// behind a pointer.
pub(crate) struct Shaped {
    pub(super) text: SmallString,
    pub(super) runs: Few<TextRun>,
    /// Default height and strut extents as [`LineMetrics::bits`] has them.
    pub(super) metrics: MetricBits,
    pub(super) base_rtl: Option<bool>,
    /// Laid out unwrapped and left-aligned. The reusable layout cache currently accepts only left-to-right
    /// paragraphs; right-to-left paragraphs use the general layout path.
    pub(super) unwrapped: Option<Arc<Paragraph>>,
    /// Its min-content width once worked out, NaN before.
    pub(super) min_content: f32,
    /// Left-aligned layouts at widths it wraps at (as bits), the most recent last.
    pub(super) wrapped: Option<Box<Wrapped>>,
}

/// What a place in the paragraph cache holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mark {
    /// No paragraph.
    Free,
    /// A paragraph not laid out since the last [`TextEngine::trim`].
    Kept,
    /// A paragraph laid out since then.
    Used,
}

impl Default for Shaped {
    fn default() -> Shaped {
        Shaped {
            text: SmallString::new(),
            runs: Few::default(),
            metrics: [NO_LINE_HEIGHT, NO_LINE_HEIGHT, NO_LINE_HEIGHT, 0, 0, 0],
            base_rtl: None,
            unwrapped: None,
            min_content: f32::NAN,
            wrapped: None,
        }
    }
}

impl Shaped {
    pub(super) fn is(&self, text: &str, runs: &[TextRun], metrics: MetricBits, base_rtl: Option<bool>) -> bool {
        self.base_rtl == base_rtl && self.metrics == metrics && self.text == *text && *self.runs == *runs
    }

    /// Its key in the cache, worked out again.
    pub(super) fn key(&self) -> u64 {
        shaped_key(&self.text, &self.runs, self.metrics, self.base_rtl)
    }

    /// Its wrapped layouts.
    pub(super) fn wrapped(&self) -> &[((u128, u32), Arc<Paragraph>)] {
        self.wrapped.as_deref().map_or(&[], Vec::as_slice)
    }

    /// Its wrapped layouts, to change.
    pub(super) fn wrapped_mut(&mut self) -> &mut Wrapped {
        self.wrapped.get_or_insert_default()
    }
}

/// A paragraph's left-aligned layouts at widths it wraps at (as bits, with a fitted box's height), the most
/// recent last.
pub(super) type Wrapped = Vec<((u128, u32), Arc<Paragraph>)>;

/// [`Shaped::metrics`] for no line height.
pub(super) const NO_LINE_HEIGHT: u32 = u32::MAX;

/// A line that is one inline box: its run, its metrics, its base direction and the line laid out.
pub(super) type Boxed = (TextRun, LineMetrics, Option<bool>, Arc<Paragraph>);

/// How many lines of one inline box [`TextEngine::unwrapped_fresh`] keeps to share: rows with a few kinds of button
/// ask for each kind in turn.
pub(super) const BOXED: usize = 4;

/// A line height as a cache key has it: its bits, every NaN alike (so none is [`NO_LINE_HEIGHT`]), or
/// [`NO_LINE_HEIGHT`] for none.
pub(super) fn line_bits(line_height: Option<f32>) -> u32 {
    match line_height {
        None => NO_LINE_HEIGHT,
        Some(h) if h.is_nan() => f32::NAN.to_bits(),
        Some(h) => h.to_bits(),
    }
}

const _: () = assert!(size_of::<usize>() != 8 || size_of::<Shaped>() == 192);

pub(super) fn shaped_key(text: &str, runs: &[TextRun], metrics: MetricBits, base_rtl: Option<bool>) -> u64 {
    let mut h = FastHasher::default();
    text.hash(&mut h);
    metrics.hash(&mut h);
    base_rtl.hash(&mut h);
    for r in runs {
        r.range.hash(&mut h);
        r.font.hash(&mut h);
        r.size.to_bits().hash(&mut h);
        line_bits(r.line_height).hash(&mut h);
        r.style.hash(&mut h);
        r.letter_spacing.to_bits().hash(&mut h);
        r.language.hash(&mut h);
        if let Some(b) = &r.inline_box {
            [b.width, b.ascent, b.descent].map(f32::to_bits).hash(&mut h);
        }
        r.edges.map(f32::to_bits).hash(&mut h);
        r.spaces.hash(&mut h);
        r.features.hash(&mut h);
        r.spacing.hash_into(&mut h);
        match r.vertical_align {
            VerticalAlign::Raise(by) => by.to_bits().hash(&mut h),
            VerticalAlign::Top => 1u8.hash(&mut h),
            VerticalAlign::Bottom => 2u8.hash(&mut h),
        }
    }
    h.finish()
}

/// How many wrapped layouts a paragraph keeps: layout measures at one width and places at another.
pub(super) const WRAPPED_KEPT: usize = 2;
/// How many dropped entries the cache keeps to fill again.
pub(super) const SPARE_KEPT: usize = 4096;

/// How many paragraphs let go of are kept to lay out into again.
pub(super) const PARAGRAPHS_KEPT: usize = 64;

/// Keeps an entry dropped from the cache, to fill again, its wrapped layouts going straight to `paragraphs` for
/// whatever text wraps next (rather than waiting for the entry to come round).
pub(super) fn retire(spare: &mut VecDeque<Shaped>, paragraphs: &mut Vec<Arc<Paragraph>>, mut s: Shaped) {
    if let Some(wrapped) = s.wrapped.as_deref_mut() {
        let room = PARAGRAPHS_KEPT.saturating_sub(paragraphs.len()).min(wrapped.len());
        paragraphs.extend(wrapped.drain(..room).map(|(_, p)| p));
    }
    if spare.len() < SPARE_KEPT {
        spare.push_back(s);
    }
}

/// Whether nothing but the one holding it holds a paragraph, so it may be laid out into again.
pub(super) fn unshared(p: &Arc<Paragraph>) -> bool {
    Arc::strong_count(p) == 1 && Arc::weak_count(p) == 0
}
