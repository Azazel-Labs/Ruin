//! Shaping and laying out paragraphs, with the caches that keep them between frames.

use super::*;

impl TextEngine {
    /// Lays out `text` in `runs` (which should cover it, in order). Reuses the paragraph's shaping from an
    /// earlier call whenever its lines fit the width unbroken.
    pub fn layout(&mut self, text: &str, runs: &[TextRun], params: &ParagraphParams) -> Paragraph {
        Arc::unwrap_or_clone(self.layout_shared(text, runs, params))
    }

    /// [`TextEngine::layout`], shared with the cache: left-aligned text that fits its width unbroken costs
    /// nothing to lay out again.
    pub fn layout_shared(&mut self, text: &str, runs: &[TextRun], params: &ParagraphParams) -> Arc<Paragraph> {
        if runs.is_empty() {
            return Arc::default();
        }
        match self.cached(text, runs, params) {
            Some(p) if params.align == TextAlign::Left => p.clone(),
            Some(p) => Arc::new(align_paragraph(p, text, params.width, params.align)),
            None => Arc::new(self.layout_uncached(text, runs, params).0),
        }
    }

    /// [`TextEngine::layout_shared`] without aligning the lines, which costs a copy of the paragraph: returns
    /// the paragraph and the alignment still to apply to its lines, in `params.width` (or the widest line's),
    /// with [`Line::shift`]. Left-aligned text, and text with right-to-left lines, comes back aligned.
    pub fn layout_unaligned(
        &mut self,
        text: &str,
        runs: &[TextRun],
        params: &ParagraphParams,
    ) -> (Arc<Paragraph>, TextAlign) {
        if runs.is_empty() {
            return (Arc::default(), TextAlign::Left);
        }
        match self.cached(text, runs, params) {
            Some(p) if params.align.distributes() => (
                Arc::new(align_paragraph(p, text, params.width, params.align)),
                TextAlign::Left,
            ),
            Some(p) => (p.clone(), params.align),
            None => (Arc::new(self.layout_uncached(text, runs, params).0), TextAlign::Left),
        }
    }

    /// [`TextEngine::layout_unaligned`] with its lines set beside `bands` (see [`Band`]): laid out afresh, past the
    /// cache, and aligned.
    pub fn layout_around(
        &mut self,
        text: &str,
        runs: &[TextRun],
        params: &ParagraphParams,
        bands: &[Band],
    ) -> Arc<Paragraph> {
        if runs.is_empty() {
            return Arc::default();
        }
        self.bands.clear();
        self.bands.extend_from_slice(bands);
        let p = self.layout_uncached(text, runs, params).0;
        self.bands.clear();
        Arc::new(p)
    }

    /// `p`, whose lines were laid out from `text` in the width of `params` but not fitted, trimmed or aligned, with that
    /// done to them all as one paragraph.
    pub(crate) fn fitted(&mut self, p: &Paragraph, text: &str, params: &ParagraphParams) -> Paragraph {
        let mut p = p.clone();
        p.id = paragraph_id();
        let by = match (params.fit, params.width) {
            (Some(fit), Some(width)) => fit_lines(&mut p, text, width, fit),
            _ => [1.0; 2],
        };
        self.trim_paragraph(&mut p, params.metrics.trim.scaled(by));
        align_paragraph(&p, text, params.width, params.align)
    }

    /// [`TextEngine::measure`] with its lines set beside `bands`, past the cache.
    pub fn measure_around(
        &mut self,
        text: &str,
        runs: &[TextRun],
        params: &ParagraphParams,
        bands: &[Band],
    ) -> (f32, f32) {
        if runs.is_empty() {
            return (0.0, 0.0);
        }
        self.bands.clear();
        self.bands.extend_from_slice(bands);
        let mut p = std::mem::take(&mut self.scratch);
        self.layout_uncached_into(text, runs, params, &mut p);
        self.bands.clear();
        let size = (p.content_width, p.height);
        self.scratch = p;
        size
    }

    /// The size laying out would give, without the glyphs: the widest line's ink advance (trailing spaces
    /// excluded) and the lines' height.
    pub fn measure(&mut self, text: &str, runs: &[TextRun], params: &ParagraphParams) -> (f32, f32) {
        if runs.is_empty() {
            return (0.0, 0.0);
        }
        match self.cached(text, runs, params) {
            Some(p) => (p.content_width, p.height),
            None => {
                let mut p = std::mem::take(&mut self.scratch);
                self.layout_uncached_into(text, runs, params, &mut p);
                let size = (p.content_width, p.height);
                self.scratch = p;
                size
            }
        }
    }

    /// The paragraph's left-aligned layout at the width `params` asks for, from the cache, made if need be;
    /// `None` for paragraphs with right-to-left lines.
    pub(crate) fn cached(&mut self, text: &str, runs: &[TextRun], params: &ParagraphParams) -> Option<&Arc<Paragraph>> {
        let key = self.shaped_entry(text, runs, params.metrics, params.base_rtl);
        let entry = self.at(key);
        let unwrapped = entry.unwrapped.as_ref()?;
        let content_width = unwrapped.content_width;
        // More lines than a clamp keeps (lines its text breaks itself): laid out apart, unwrapped or not.
        let clamps = params.max_lines.is_some_and(|m| unwrapped.lines.len() > usize::from(m));
        let width = match params.width {
            // Fitted lines are as wide as their room says.
            Some(w) if params.wrap && !fits_unbroken(w, content_width) || params.fit.is_some() => Some(w),
            // It fits unbroken.
            _ if !clamps => return self.at(key).unwrapped.as_ref(),
            _ => None,
        };
        // Its width, how its words break, how many lines it keeps, whether it wraps (only a fitted line may not),
        // and how it's fitted.
        let (fit, fit_height) = TextFit::key(params.fit);
        let bits = (
            (width.map_or(u32::MAX, f32::to_bits) as u64
                | (params.break_words as u64) << 32
                | u64::from(params.max_lines.map_or(0, |m| m.wrapping_add(1))) << 40
                | u64::from(params.wrap) << 56
                | (params.wrap_style as u64) << 57) as u128
                | u128::from(fit) << 64,
            fit_height,
        );
        if !entry.wrapped().iter().any(|(b, _)| *b == bits) {
            let start = ParagraphParams {
                width,
                wrap: params.wrap && width.is_some(),
                break_words: params.break_words,
                align: TextAlign::Left,
                metrics: params.metrics,
                base_rtl: params.base_rtl,
                max_lines: params.max_lines,
                fit: params.fit,
                wrap_style: params.wrap_style,
            };
            // The oldest layout makes way, its buffers filled again when nothing else holds it.
            let wrapped = self.entry(key).wrapped_mut();
            let mut p = match (wrapped.len() >= WRAPPED_KEPT).then(|| wrapped.remove(0).1) {
                Some(p) if unshared(&p) => p,
                Some(p) => {
                    self.keep_paragraph(p);
                    self.spare_paragraph()
                }
                None => self.spare_paragraph(),
            };
            self.layout_uncached_into(text, runs, &start, Arc::get_mut(&mut p).expect("not shared"));
            self.entry(key).wrapped_mut().push((bits, p));
        }
        self.at(key).wrapped().iter().find(|(b, _)| *b == bits).map(|(_, p)| p)
    }

    /// Drops a paragraph from the cache: it's laid out no more. (The next [`TextEngine::trim`] would, but a host
    /// that lays out only what changed may not call it.)
    pub fn forget(&mut self, text: &str, runs: &[TextRun], metrics: impl Into<LineMetrics>, base_rtl: Option<bool>) {
        let metrics = metrics.into();
        let bits = metrics.bits();
        let key = shaped_key(text, runs, bits, base_rtl);
        if self.find(key).is_some_and(|s| s.is(text, runs, bits, base_rtl)) {
            self.remove(key);
        }
    }

    /// The paragraph laid out unwrapped and left-aligned, from the cache, made if need be, with its key there
    /// (for [`TextEngine::forget_unwrapped`]); `None` with no runs, or with right-to-left lines. Wherever it
    /// [`fits_unbroken`], it's what every layout of the paragraph is, and its content width the min-content
    /// width of text without spaces: a caller that keeps it needn't ask again.
    pub fn unwrapped(
        &mut self,
        text: &str,
        runs: &[TextRun],
        metrics: impl Into<LineMetrics>,
        base_rtl: Option<bool>,
    ) -> Option<(u64, Arc<Paragraph>)> {
        let metrics = metrics.into();
        if runs.is_empty() {
            return None;
        }
        let key = self.shaped_entry(text, runs, metrics, base_rtl);
        self.at(key).unwrapped.clone().map(|p| (key, p))
    }

    /// [`TextEngine::unwrapped`]'s paragraph made afresh and kept out of the cache, for text that changes (a
    /// number counting, a clock): no key to hash, no entry to make and forget, laid out into `reuse` when
    /// nothing else holds it. `None` with no runs, or with right-to-left lines.
    ///
    /// A line that is one inline box is shared by the next ones alike: a page has a button or an icon in every row.
    pub fn unwrapped_fresh(
        &mut self,
        text: &str,
        runs: &[TextRun],
        metrics: impl Into<LineMetrics>,
        base_rtl: Option<bool>,
        reuse: Option<Arc<Paragraph>>,
    ) -> Option<Arc<Paragraph>> {
        let metrics = metrics.into();
        if runs.is_empty() {
            return None;
        }
        let boxed = match runs {
            [run] if run.inline_box.is_some() && run.range == (0..text.len()) => Some(run),
            _ => None,
        };
        if let Some(run) = boxed
            && let Some(at) = self
                .boxed
                .iter()
                .rposition(|b| b.0 == *run && b.1 == metrics && b.2 == base_rtl)
        {
            return Some(self.boxed[at].3.clone());
        }
        let mut p = reuse
            .filter(|p| Arc::strong_count(p) == 1 && Arc::weak_count(p) == 0)
            .unwrap_or_default();
        let laid = self.unwrapped_into(text, runs, metrics, base_rtl, Arc::get_mut(&mut p).expect("not shared"));
        if let Some(run) = boxed.filter(|_| laid) {
            if self.boxed.len() == BOXED {
                self.boxed.remove(0);
            }
            self.boxed.push((run.clone(), metrics, base_rtl, p.clone()));
        }
        laid.then_some(p)
    }

    /// [`TextEngine::unwrapped_fresh`]'s paragraph laid out into `out`. False with no runs, or with right-to-left
    /// lines, when `out` holds nothing to use.
    pub fn unwrapped_into(
        &mut self,
        text: &str,
        runs: &[TextRun],
        metrics: impl Into<LineMetrics>,
        base_rtl: Option<bool>,
        out: &mut Paragraph,
    ) -> bool {
        let metrics = metrics.into();
        if runs.is_empty() {
            return false;
        }
        // The usual label or number, as [`TextEngine::lay_out_into`] would begin with it.
        if let [run] = runs
            && metrics.trim.is_none()
            && !run.spacing.ends_at_break
            && is_ordinary(text, run, base_rtl)
            && self.ascii_line(text, run, metrics, out)
        {
            out.clamped = false;
            return true;
        }
        let params = ParagraphParams {
            width: None,
            wrap: false,
            break_words: BreakWords::Overflowing,
            align: TextAlign::Left,
            metrics,
            base_rtl,
            max_lines: None,
            fit: None,
            wrap_style: Default::default(),
        };
        !self.layout_uncached_into(text, runs, &params, out)
    }

    /// The engine's fonts, to share, and `n` workers to lay out text on them at once, a thread to a worker.
    pub fn workers(&mut self, n: usize) -> (SharedFonts<'_>, &mut [TextWorker]) {
        let fallback = self.instance(self.builtin, 400);
        while self.workers.len() < n {
            self.workers.push(TextWorker {
                shaper: Shaper::new(),
                laid: Paragraphs::default(),
            });
        }
        let fonts = SharedFonts {
            fonts: &self.fonts,
            fallback,
            falls_back: self.falls_back(),
            own_way: &self.own_way,
            chain_of: &self.chain_of,
        };
        (fonts, &mut self.workers[..n])
    }

    /// [`TextEngine::forget`] for a paragraph [`TextEngine::unwrapped`] gave, by its key, without looking at
    /// its text.
    pub fn forget_unwrapped(&mut self, key: u64, paragraph: &Arc<Paragraph>) {
        let same = |s: &Shaped| s.unwrapped.as_ref().is_some_and(|u| Arc::ptr_eq(u, paragraph));
        if self.find(key).is_some_and(same) {
            self.remove(key);
        }
    }

    /// A paragraph to lay out into: one let go of that nothing holds any more, or a new one.
    pub(crate) fn spare_paragraph(&mut self) -> Arc<Paragraph> {
        match self.paragraphs.iter().rposition(unshared) {
            Some(i) => self.paragraphs.swap_remove(i),
            None => Arc::default(),
        }
    }

    /// Keeps a paragraph let go of, for [`TextEngine::spare_paragraph`].
    pub(crate) fn keep_paragraph(&mut self, p: Arc<Paragraph>) {
        if self.paragraphs.len() < PARAGRAPHS_KEPT {
            self.paragraphs.push(p);
        }
    }

    /// The cache entry [`TextEngine::shaped_entry`] made or found.
    pub(crate) fn entry(&mut self, key: u64) -> &mut Shaped {
        &mut self.entries[self.shaped[&key] as usize]
    }

    /// [`TextEngine::entry`], to read.
    pub(crate) fn at(&self, key: u64) -> &Shaped {
        &self.entries[self.shaped[&key] as usize]
    }

    /// The cache entry under `key`, if there is one.
    pub(crate) fn find(&self, key: u64) -> Option<&Shaped> {
        self.shaped.get(&key).map(|&i| &self.entries[i as usize])
    }

    /// Drops the cache entry under `key`, keeping its buffers.
    pub(crate) fn remove(&mut self, key: u64) {
        if let Some(i) = self.shaped.remove(&key) {
            self.free_entries.push(i);
            self.marks[i as usize] = Mark::Free;
            let s = std::mem::take(&mut self.entries[i as usize]);
            retire(&mut self.spare, &mut self.paragraphs, s);
        }
    }

    /// The key of the cache entry for a paragraph, with its unwrapped layout, made if it's new.
    pub(crate) fn shaped_entry(
        &mut self,
        text: &str,
        runs: &[TextRun],
        metrics: LineMetrics,
        base_rtl: Option<bool>,
    ) -> u64 {
        let bits = metrics.bits();
        let key = shaped_key(text, runs, bits, base_rtl);
        if let Some(&i) = self.shaped.get(&key)
            && self.entries[i as usize].is(text, runs, bits, base_rtl)
        {
            self.marks[i as usize] = Mark::Used;
            return key;
        }
        let params = ParagraphParams {
            width: None,
            wrap: false,
            break_words: BreakWords::Overflowing,
            align: TextAlign::Left,
            metrics,
            base_rtl,
            max_lines: None,
            fit: None,
            wrap_style: Default::default(),
        };
        // The oldest spare entry, unless a layout still holds its paragraph: then it goes to the back, and the
        // spares grow until the oldest are let go by the time they come round.
        let free = |s: &Shaped| {
            s.unwrapped
                .as_ref()
                .is_none_or(|p| Arc::strong_count(p) == 1 && Arc::weak_count(p) == 0)
        };
        let mut s = match self.spare.pop_front() {
            Some(s) if free(&s) => s,
            Some(s) => {
                self.spare.push_back(s);
                Shaped::default()
            }
            None => Shaped::default(),
        };
        let mut p = match s.unwrapped.take() {
            Some(p) => p,
            None => self.spare_paragraph(),
        };
        if let Some(wrapped) = s.wrapped.as_deref_mut() {
            for (_, w) in wrapped.drain(..) {
                self.keep_paragraph(w);
            }
        }
        let rtl = self.layout_uncached_into(text, runs, &params, Arc::get_mut(&mut p).expect("not shared"));
        s.text.set(text);
        s.runs.clear();
        s.runs.extend_from_slice(runs);
        s.metrics = bits;
        s.base_rtl = base_rtl;
        s.unwrapped = (!rtl).then_some(p);
        s.min_content = f32::NAN;
        match self.shaped.get(&key) {
            // Another paragraph with the same key: this one takes its place.
            Some(&i) => {
                let old = std::mem::replace(&mut self.entries[i as usize], s);
                retire(&mut self.spare, &mut self.paragraphs, old);
                self.marks[i as usize] = Mark::Used;
            }
            None => {
                let i = match self.free_entries.pop() {
                    Some(i) => {
                        self.entries[i as usize] = s;
                        self.marks[i as usize] = Mark::Used;
                        i
                    }
                    None => {
                        self.entries.push(s);
                        self.marks.push(Mark::Used);
                        self.entries.len() as u32 - 1
                    }
                };
                self.shaped.insert(key, i);
            }
        }
        key
    }

    /// Makes room in the cache for `paragraphs` more, so a first layout of many doesn't grow it over and over.
    pub fn reserve(&mut self, paragraphs: usize) {
        self.shaped.reserve(paragraphs);
        self.entries.reserve(paragraphs.saturating_sub(self.free_entries.len()));
        self.marks.reserve(paragraphs.saturating_sub(self.free_entries.len()));
    }

    /// Gives back what [`TextEngine::reserve`] made room for and a first layout didn't fill: texts that are the same
    /// share a paragraph, as the labels of a page's buttons do.
    pub(crate) fn fit(&mut self) {
        let len = self.entries.len();
        if self.entries.capacity() - len > len / 8 {
            self.entries.shrink_to(len + len / 32);
            self.marks.shrink_to(len + len / 32);
        }
    }

    /// Forgets the paragraphs not laid out (or measured) since the last call, unless their unwrapped layout is
    /// still held (by a caller that keeps it, see [`TextEngine::unwrapped`]). A host that lays out every
    /// paragraph each pass calls this after one, so the cache holds what's on the page.
    pub fn trim(&mut self) {
        // Down the marks, not the map: an entry is looked at only when it wasn't laid out.
        for (i, mark) in self.marks.iter_mut().enumerate() {
            match *mark {
                Mark::Used => *mark = Mark::Kept,
                Mark::Free => {}
                Mark::Kept => {
                    let s = &mut self.entries[i];
                    if s.unwrapped.as_ref().is_some_and(|p| Arc::strong_count(p) > 1) {
                        continue;
                    }
                    let at = self.shaped.remove(&s.key());
                    debug_assert_eq!(at, Some(i as u32), "an entry is under its key");
                    retire(&mut self.spare, &mut self.paragraphs, std::mem::take(s));
                    self.free_entries.push(i as u32);
                    *mark = Mark::Free;
                }
            }
        }
    }

    /// Lays out with no cache, and says whether any line is right to left.
    pub(crate) fn layout_uncached(
        &mut self,
        text: &str,
        runs: &[TextRun],
        params: &ParagraphParams,
    ) -> (Paragraph, bool) {
        let mut p = Paragraph::default();
        let rtl = self.layout_uncached_into(text, runs, params, &mut p);
        (p, rtl)
    }

    /// [`TextEngine::layout_uncached`] into `out`, reusing its buffers.
    pub(crate) fn layout_uncached_into(
        &mut self,
        text: &str,
        runs: &[TextRun],
        params: &ParagraphParams,
        out: &mut Paragraph,
    ) -> bool {
        profiling::scope!("ruin shape text");
        let (rtl, fitted) = self.lay_out_into(text, runs, params, out);
        // Scaled only when there's a trim: with none, the compiler multiplies whatever is in its place, and a number too
        // small for a float's usual form there costs more than laying out the text does.
        let trim = params.metrics.trim;
        if !trim.is_none() {
            self.trim_paragraph(out, trim.scaled(fitted));
        }
        rtl
    }

    /// [`TextEngine::layout_uncached_into`] before its lines are trimmed, with the factors its first and last
    /// lines' text was fitted by (1 when it wasn't), which the edges they're trimmed to grow or shrink by too.
    fn lay_out_into(
        &mut self,
        text: &str,
        runs: &[TextRun],
        params: &ParagraphParams,
        out: &mut Paragraph,
    ) -> (bool, [f32; 2]) {
        let text = match runs.last() {
            Some(r) if r.spacing.ends_at_break => text.strip_suffix('\n').unwrap_or(text),
            _ => text,
        };
        // The usual label or number, unwrapped: straight into `out`. With no width, one line lands where any
        // alignment puts it.
        if let [run] = runs
            && params.width.is_none()
            && is_ordinary(text, run, params.base_rtl)
            && self.ascii_line(text, run, params.metrics, out)
        {
            // Its lines are those its text breaks itself: a clamp still keeps the first.
            clamp_lines(out, params.max_lines);
            return (false, [1.0; 2]);
        }
        // A button alone in its line.
        if let [run] = runs
            && params.width.is_none()
            && params.base_rtl != Some(true)
            && run.range == (0..text.len())
            && self.bands.is_empty()
            && box_line(run, params.metrics, out)
        {
            out.clamped = false;
            return (false, [1.0; 2]);
        }
        // One font list per distinct font: the font, then the built-in as a fallback for characters it lacks.
        let (mut ids, mut spans) = (std::mem::take(&mut self.ids), std::mem::take(&mut self.spans));
        ids.clear();
        spans.clear();
        for r in runs {
            let k = ids.iter().position(|&f| f == r.font).unwrap_or_else(|| {
                ids.push(r.font);
                ids.len() - 1
            });
            let line_height = r.line_height.or(params.metrics.height);
            let primary = self.first_available(r.font);
            let span = Span {
                range: r.range.clone(),
                fonts: k,
                size: r.size,
                style: r.style,
                language: spoken(r.language),
                letter_spacing: r.letter_spacing,
                inline_box: r.inline_box.as_deref().copied(),
                vertical_align: r.vertical_align,
                edges: r.edges,
                spaces: r.spaces,
                nowrap: r.spacing.nowrap,
                breaking: r.spacing.breaking.into(),
                line_height,
                line_box: self
                    .fonts
                    .get(primary.0 as usize)
                    .map(|f| line_box(f, r.size, line_height)),
            };
            self.push_spans(&mut spans, text, r, span);
        }
        let joined = joined::join_spans(runs, &mut spans);
        self.follow_chains(text, &ids);
        self.split_emoji(text, &mut ids, &mut spans);
        self.stand_spans(text, runs, &ids, &mut spans);
        let fallback = self.instance(self.builtin, 400);
        // Each run's features over its own bytes (HarfBuzz's `tag[start:end]=value`), for this layout only.
        for r in runs {
            r.features.append_to(&mut self.shaper, r.range.clone());
        }

        let style = ParagraphStyle {
            width: params.width,
            wrap: params.wrap,
            break_words: params.break_words,
            align: Align::Start,
            line_spacing: 1.0,
            strut: params.metrics.strut,
            base_rtl: params.base_rtl,
        };
        let (rtl, fitted) = match (params.fit, params.width) {
            // Beside floats, lines aren't fitted.
            (Some(fit), Some(width)) if fit.lines == FitLines::Box && self.bands.is_empty() => {
                self.box_fit(text, &ids, &mut spans, &style, fallback, params, fit, width, out)
            }
            _ => {
                let how = (params.wrap_style, params.max_lines);
                let rtl = self.lay_spaced(text, &ids, &spans, &style, fallback, runs, how, out);
                let fitted = match (params.fit, params.width) {
                    (Some(fit), Some(width)) if self.bands.is_empty() => fit_lines(out, text, width, fit),
                    _ => [1.0; 2],
                };
                (rtl, fitted)
            }
        };
        if joined {
            joined::restyle(runs, &mut out.glyphs);
        }
        if !self.bands.is_empty()
            && spans.len() > 1
            && let Some(width) = params.width
        {
            refine_insets(out, &self.bands, params.align, width);
        }
        // Glyphux aligns relative to each bidi paragraph. Ruin layout has already resolved CSS alignment
        // to a physical side; apply it once, independently of the paragraph's embedding level.
        let width = params.width.unwrap_or(out.content_width);
        if params.align.distributes() {
            let Paragraph { glyphs, lines, .. } = out;
            for line in &mut *lines {
                distribute(&mut glyphs[line.glyphs.clone()], line, text, width, params.align);
            }
            (self.ids, self.spans) = (ids, spans);
            self.shaper.features.clear();
            return (rtl, fitted);
        }
        for line in &mut out.lines {
            let [left, right] = line.inset;
            let x = match params.align {
                TextAlign::Left => left,
                TextAlign::Right => width - right - line.width,
                TextAlign::Center | TextAlign::SpaceBetween | TextAlign::SpaceAround | TextAlign::Justify(_) => {
                    left + 0.5 * (width - left - right - line.width)
                }
            };
            // A line too long for its room starts at its start edge (see `Line::shift`).
            let x = line.start_if_too_long(x, width);
            let shift = x - line.x;
            if shift != 0.0 {
                for glyph in &mut out.glyphs[line.glyphs.clone()] {
                    glyph.x += shift;
                }
                line.x = x;
            }
        }
        (self.ids, self.spans) = (ids, spans);
        self.shaper.features.clear();
        (rtl, fitted)
    }

    /// Shapes and breaks `spans` of `text` as `style` sets them, into `out` (unaligned and unclamped): each span's
    /// font from its list in `ids`, `fallback` after it. Returns whether any line is right-to-left.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn lay_lines(
        &mut self,
        text: &str,
        ids: &[FontId],
        spans: &[Span],
        style: &ParagraphStyle,
        fallback: FontId,
        out: &mut Paragraph,
    ) -> bool {
        // Each span's fonts before any fallback where a family's faces each draw some characters: the span's
        // font, the rest of its family's alike to it, then the built-in.
        let chains: Option<Vec<Vec<FontId>>> = ids.iter().any(|&f| !self.segments_of(f).is_empty()).then(|| {
            ids.iter()
                .map(|&f| {
                    let mut chain = vec![f];
                    chain.extend_from_slice(self.segments_of(f));
                    if f != fallback {
                        chain.push(fallback);
                    }
                    chain
                })
                .collect()
        });
        // The lists, on the stack for the usual few fonts.
        let fonts = &self.fonts;
        let ranges = &self.ranges;
        let pair = |f: FontId| [&fonts[f.0 as usize], &fonts[fallback.0 as usize]];
        let list = |k: usize, p: &[&ShapingFont; 2]| -> usize { if ids[k] == fallback { 1 } else { p.len() } };
        let has = |f: &ShapingFont, c| sets(f, c) && in_ranges(&ranges[f.id as usize], c);
        if let Some(chains) = &chains {
            let lists: Vec<Vec<&ShapingFont>> = chains
                .iter()
                .map(|c| c.iter().map(|f| &fonts[f.0 as usize]).collect())
                .collect();
            let lists: Vec<&[&ShapingFont]> = lists.iter().map(Vec::as_slice).collect();
            paragraph::layout_around_into(
                &mut self.shaper,
                text,
                spans,
                &lists,
                style,
                &self.bands,
                has,
                &mut self.laid,
            );
        } else if ids.len() <= STACK_FONTS {
            let pairs: [[&ShapingFont; 2]; STACK_FONTS] =
                std::array::from_fn(|k| pair(ids.get(k).copied().unwrap_or(fallback)));
            let lists: [&[&ShapingFont]; STACK_FONTS] = std::array::from_fn(|k| {
                let p = &pairs[k];
                &p[..if k < ids.len() { list(k, p) } else { 1 }]
            });
            paragraph::layout_around_into(
                &mut self.shaper,
                text,
                spans,
                &lists[..ids.len()],
                style,
                &self.bands,
                has,
                &mut self.laid,
            );
        } else {
            let pairs: Vec<[&ShapingFont; 2]> = ids.iter().map(|&f| pair(f)).collect();
            let lists: Vec<&[&ShapingFont]> = pairs.iter().enumerate().map(|(k, p)| &p[..list(k, p)]).collect();
            paragraph::layout_around_into(
                &mut self.shaper,
                text,
                spans,
                &lists,
                style,
                &self.bands,
                has,
                &mut self.laid,
            );
        }
        // Characters no font in the lists has come out as glyph 0: laid out again with the fallback fonts that
        // have them (the host's, then with installed fonts the platform's) after the built-in.
        let extra = if self.falls_back() && self.laid.glyphs.iter().any(|g| g.glyph == 0) {
            self.fallbacks_for(text, ids, reads_nastaliq(text, spans))
        } else {
            Vec::new()
        };
        // Each span's, at its weight.
        let extra: Vec<Vec<FontId>> = if extra.is_empty() {
            Vec::new()
        } else {
            ids.iter()
                .map(|&f| {
                    let mut at = Vec::with_capacity(extra.len());
                    self.fallbacks_at_weight_of(f, &extra, &mut at);
                    at
                })
                .collect()
        };
        // Each span's fonts before the fallbacks.
        let chain = |k: usize| -> Vec<FontId> {
            match &chains {
                Some(c) => c[k].clone(),
                None if ids[k] == fallback => vec![fallback],
                None => vec![ids[k], fallback],
            }
        };
        if !extra.is_empty() {
            let fonts = &self.fonts;
            let ranges = &self.ranges;
            let has = |f: &ShapingFont, c| sets(f, c) && in_ranges(&ranges[f.id as usize], c);
            let lists: Vec<Vec<&ShapingFont>> = (0..ids.len())
                .zip(&extra)
                .map(|(k, extra)| chain(k).iter().chain(extra).map(|e| &fonts[e.0 as usize]).collect())
                .collect();
            let lists: Vec<&[&ShapingFont]> = lists.iter().map(Vec::as_slice).collect();
            paragraph::layout_around_into(
                &mut self.shaper,
                text,
                spans,
                &lists,
                style,
                &self.bands,
                has,
                &mut self.laid,
            );
        }
        // A glyph's font by its span's list and its place in it: the run's font, the rest of its family's alike
        // to it, the built-in unless that's the run's font, then the fallbacks.
        let pick = |k: usize, i: usize| match &chains {
            Some(c) if i < c[k].len() => c[k][i],
            Some(c) => extra[k][i - c[k].len()],
            None => {
                let builtin_at = usize::from(ids[k] != fallback);
                match i {
                    0 => ids[k],
                    i if i <= builtin_at => fallback,
                    i => extra[k][i - 1 - builtin_at],
                }
            }
        };
        fill_paragraph(&self.laid, pick, out)
    }

    /// Lays `text` out fitted to its box (see [`FitLines::Box`]): at its size over a factor, in the width over it
    /// (inline boxes, inline edges and set line heights over it too), then scaled by it, the largest that fits
    /// found by halving the range between one that fits and one that doesn't. Returns whether any line is
    /// right-to-left, and the factor as its first and last lines'.
    #[allow(clippy::too_many_arguments)]
    fn box_fit(
        &mut self,
        text: &str,
        ids: &[FontId],
        spans: &mut [Span],
        style: &ParagraphStyle,
        fallback: FontId,
        params: &ParagraphParams,
        fit: TextFit,
        width: f32,
        out: &mut Paragraph,
    ) -> (bool, [f32; 2]) {
        type Base = (Option<InlineBox>, [f32; 2], Option<f32>, Option<LineStrut>);
        let base: Vec<Base> = spans
            .iter()
            .map(|s| (s.inline_box, s.edges, s.line_height, s.line_box))
            .collect();
        // Whether its lines are right-to-left, and the factor `out` was last laid out at.
        let (rtl, at) = (std::cell::Cell::new(false), std::cell::Cell::new(f32::NAN));
        let mut fits = |e: &mut Self, s: f32, out: &mut Paragraph| -> bool {
            for (span, &(inline_box, edges, line_height, line_box)) in spans.iter_mut().zip(&base) {
                span.inline_box = inline_box.map(|b| InlineBox {
                    width: b.width / s,
                    ascent: b.ascent / s,
                    descent: b.descent / s,
                });
                span.edges = edges.map(|x| x / s);
                if !fit.scale_height {
                    span.line_height = line_height.map(|h| h / s);
                    // Half of what the height loses comes off each side.
                    let less = line_height.map_or(0.0, |h| 0.5 * (h - h / s));
                    span.line_box = line_box.map(|b| LineStrut {
                        above: b.above - less,
                        below: b.below - less,
                    });
                }
            }
            let mut style = *style;
            style.width = Some(width / s);
            if !fit.scale_height {
                style.strut = style.strut.map(|t| LineStrut {
                    above: t.above / s,
                    below: t.below / s,
                });
            }
            rtl.set(e.lay_lines(text, ids, spans, &style, fallback, out));
            clamp_lines(out, params.max_lines);
            at.set(s);
            out.content_width * s <= width + 1e-3 && fit.height.is_none_or(|h| out.height * s <= h + 1e-3)
        };
        // Grown, from 1 up to where it stops fitting (or its limit); shrunk, from 1 down to where it fits.
        let best = if fit.grow {
            let most = fit.limit.unwrap_or(BOX_FIT_MOST).min(BOX_FIT_MOST);
            // Nothing to see (no text, or only spaces) grows no taller.
            if !fits(self, 1.0, out) || out.content_width <= 0.0 {
                1.0
            } else {
                let (mut lo, mut hi) = (1.0f32, 2.0f32.min(most));
                loop {
                    if hi <= lo {
                        break lo;
                    }
                    if !fits(self, hi, out) {
                        break search(self, &mut fits, lo, hi, out);
                    }
                    if hi >= most {
                        break hi;
                    }
                    (lo, hi) = (hi, (hi * 2.0).min(most));
                }
            }
        } else if fits(self, 1.0, out) {
            1.0
        } else {
            let least = fit.limit.unwrap_or(BOX_FIT_LEAST).max(BOX_FIT_LEAST);
            if least >= 1.0 || !fits(self, least, out) {
                least.min(1.0)
            } else {
                search(self, &mut fits, least, 1.0, out)
            }
        };
        if at.get() != best {
            fits(self, best, out);
        }
        scale_paragraph(out, best);
        (rtl.get(), [best; 2])
    }

    /// Lays `text`, all in `run`, out on one line into `out` through [`paragraph::ascii_line`], as
    /// [`TextEngine::layout_uncached_into`] would with no width. Returns false, with `out`'s lines as they were,
    /// when the text takes the general way.
    pub(crate) fn ascii_line(&mut self, text: &str, run: &TextRun, metrics: LineMetrics, out: &mut Paragraph) -> bool {
        if self.own_way.get(run.font.0 as usize).copied().unwrap_or(true) {
            return false;
        }
        ascii_line(&self.fonts, &mut self.shaper, text, run, metrics, out)
    }

    /// The narrowest the text can be set without breaking inside a word: its widest word.
    pub fn min_content_width(
        &mut self,
        text: &str,
        runs: &[TextRun],
        metrics: impl Into<LineMetrics>,
        base_rtl: Option<bool>,
    ) -> f32 {
        let metrics = metrics.into();
        if runs.is_empty() {
            return 0.0;
        }
        let key = self.shaped_entry(text, runs, metrics, base_rtl);
        let entry = self.entry(key);
        if !entry.min_content.is_nan() {
            return entry.min_content;
        }
        let hyphens = text.contains('\u{ad}') && runs.iter().any(|r| r.spacing.hyphen.is_some());
        let objects = runs.iter().any(|r| r.inline_box.is_some());
        let plain = !hyphens
            && !objects
            && breaks_as_one(runs)
            && !runs.iter().any(|r| r.spaces != SpaceHandling::Hang || r.spacing.nowrap);
        // The widest word as the text shapes whole, which is how lines break: no wider, and none breaks.
        if plain
            && let Some(u) = &entry.unwrapped
            && let Some(w) = widest_word(text, runs, u)
        {
            entry.min_content = w;
            return w;
        }
        // Asks the line breaker itself at zero width, with no word broken: every line it may break overflows whole.
        // Which has the preserved spaces, the hyphens lines broken at soft hyphens end with, runs that break
        // differently, inline boxes and right-to-left text.
        let params = ParagraphParams {
            width: Some(0.0),
            wrap: true,
            break_words: BreakWords::Never,
            align: TextAlign::Left,
            metrics,
            base_rtl,
            max_lines: None,
            fit: None,
            wrap_style: Default::default(),
        };
        let mut p = std::mem::take(&mut self.scratch);
        self.layout_uncached_into(text, runs, &params, &mut p);
        let width = p.content_width;
        self.scratch = p;
        self.entry(key).min_content = width;
        width
    }

    /// A glyph's outline, in em units with y up; empty for glyphs without one (spaces).
    pub fn outline(&mut self, font: FontId, glyph: u32) -> Outline {
        self.glyphs.outline(font, glyph)
    }

    /// Every font instance loaded so far, in [`FontId`] order, as outlines need them. Fonts are only ever added:
    /// a [`Glyphs`] on another thread (a renderer's) keeps in step by adding the ones after those it has.
    pub fn glyph_fonts(&self) -> &[GlyphFont] {
        self.glyphs.fonts()
    }

    /// A [`Glyphs`] with every font loaded so far, for a renderer on another thread.
    pub fn glyphs(&self) -> Glyphs {
        let mut g = Glyphs::new();
        g.add_fonts(self.glyph_fonts());
        g
    }
}

impl GlyphSource for TextEngine {
    fn outline(&mut self, font: FontId, glyph: u32) -> Outline {
        self.glyphs.outline(font, glyph)
    }

    fn has_color(&self, font: FontId) -> bool {
        self.glyphs.has_color(font)
    }

    fn color_art(&mut self, font: FontId, glyph: u32, color: [u8; 4]) -> Option<ColorArt> {
        self.glyphs.color_art(font, glyph, color)
    }
}

/// A line broken again beside a float can lose its tallest inline box. Only give it the extra
/// space at its final height if the box still cannot fit. Otherwise the narrower line is what
/// keeps the box on the next line, as when the taller line would overlap a second, wider float.
fn refine_insets(out: &mut Paragraph, bands: &[Band], align: TextAlign, width: f32) {
    for i in 1..out.lines.len() {
        let next = &out.lines[i];
        let glyphs = &out.glyphs[next.glyphs.clone()];
        let first = if next.rtl { glyphs.last() } else { glyphs.first() };
        let Some(item) = first.filter(|g| g.glyph == INLINE_BOX && g.cluster as usize == next.range.start) else {
            continue;
        };
        let required = item.advance;
        let line = &mut out.lines[i - 1];
        if line.inset == [0.0; 2] || line.height <= 0.0 {
            continue;
        }
        let bottom = line.top + line.height;
        let mut inset = [0.0_f32; 2];
        for band in bands {
            if band.top < bottom && band.bottom > line.top {
                inset = [inset[0].max(band.left), inset[1].max(band.right)];
                if inset == line.inset {
                    break;
                }
            }
        }
        if line.width + required <= width - inset[0] - inset[1] {
            continue;
        }
        // Distribution expects the glyphs to start at the left edge before it shares out space.
        // Whole-line alignment below already moves them from line.x to their final positions.
        if align.distributes() && inset[0] != line.inset[0] {
            let shift = inset[0] - line.x;
            for glyph in &mut out.glyphs[line.glyphs.clone()] {
                glyph.x += shift;
            }
            line.x = inset[0];
        }
        line.inset = inset;
    }
}

/// Whether `run` is all of `text`, left to right as far as its paragraph goes, in a style [`TextEngine::ascii_line`] may
/// take.
#[inline(always)]
fn is_ordinary(text: &str, run: &TextRun, base_rtl: Option<bool>) -> bool {
    base_rtl != Some(true)
        && run.range == (0..text.len())
        && run.vertical_align == VerticalAlign::default()
        && run.edges == [0.0; 2]
        && run.features.is_empty()
}

/// Whether `text` is read in Nastaliq: all of its Arabic letters are in `spans` of a language that is.
pub(super) fn reads_nastaliq(text: &str, spans: &[Span]) -> bool {
    let read = |s: &Span| s.language.as_ref().is_some_and(|l| in_nastaliq(l.as_str()));
    spans.iter().any(read)
        && spans
            .iter()
            .all(|s| read(s) || !text.get(s.range.clone()).is_some_and(|t| t.contains(arabic_letter)))
}

/// The most [`FitLines::Box`] grows text with no limit, and the least it shrinks it to.
const BOX_FIT_MOST: f32 = 64.0;
const BOX_FIT_LEAST: f32 = 1.0 / 64.0;

/// The largest factor between `lo`, which fits, and `hi`, which doesn't, that `fits` within a fraction of a
/// percent.
fn search<E>(
    e: &mut E,
    fits: &mut impl FnMut(&mut E, f32, &mut Paragraph) -> bool,
    mut lo: f32,
    mut hi: f32,
    out: &mut Paragraph,
) -> f32 {
    while hi / lo > 1.002 {
        let mid = (lo * hi).sqrt();
        if fits(e, mid, out) { lo = mid } else { hi = mid }
    }
    lo
}

/// Scales laid out text by `s` about its top left: its glyphs (inline boxes' places, not their size), lines
/// and extents.
fn scale_paragraph(p: &mut Paragraph, s: f32) {
    if s == 1.0 {
        return;
    }
    for g in &mut p.glyphs {
        (g.x, g.y, g.advance) = (g.x * s, g.y * s, g.advance * s);
        if g.glyph != INLINE_BOX {
            g.size *= s;
        }
    }
    for l in &mut p.lines {
        (l.x, l.width, l.top, l.baseline, l.height) = (l.x * s, l.width * s, l.top * s, l.baseline * s, l.height * s);
        l.inset = l.inset.map(|x| x * s);
    }
    (p.height, p.content_width) = (p.height * s, p.content_width * s);
}
