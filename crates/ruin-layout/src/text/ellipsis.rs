//! A text's last line made to end in an ellipsis (CSS `block-ellipsis`), what's in its way taken off the line.

use super::spacing::BALANCED_LINES;
use super::*;

/// How much wider than its room a line may be and still fit it, for rounding.
const SLACK: f32 = 1e-3;

/// White space a line may end with, which isn't drawn before an ellipsis where it hangs.
const ENDS: [char; 3] = [' ', '\u{1680}', '\t'];

/// Line breaks, which never are.
const BREAKS: [char; 4] = ['\n', '\r', '\u{2028}', '\u{2029}'];

/// Where a line that is bytes `start..end` of `text` ends without the white space it hangs or breaks at.
fn ends(text: &str, runs: &[TextRun], start: usize, mut end: usize) -> usize {
    while let Some(c) = text[start..end].chars().next_back() {
        let at = end - c.len_utf8();
        let hangs = || {
            let run = runs.iter().find(|r| r.range.contains(&at));
            !run.is_some_and(|r| matches!(r.spaces, SpaceHandling::Preserve | SpaceHandling::BreakSpaces))
        };
        if !BREAKS.contains(&c) && !(ENDS.contains(&c) && hangs()) {
            break;
        }
        end = at;
    }
    end
}

impl TextEngine {
    /// `p`, which `text` in `runs` was laid out as with `params` (its lines at the left, not fitted), with its last line
    /// ending in `end`, set in `run`. What there's no room for beside it goes: back to where the line may break, or
    /// else, with nowhere to, to between two characters.
    pub(crate) fn ended(
        &mut self,
        p: &Paragraph,
        text: &str,
        runs: &[TextRun],
        params: &ParagraphParams,
        (end, run): (&str, &TextRun),
    ) -> Paragraph {
        let (Some(line), Some(width)) = (p.lines.last().cloned(), params.width) else {
            return p.clone();
        };
        let plain = ParagraphParams {
            base_rtl: params.base_rtl,
            width: None,
            wrap: false,
            break_words: BreakWords::Never,
            align: TextAlign::Left,
            metrics: LineMetrics::default(),
            max_lines: Some(1),
            fit: None,
            wrap_style: WrapStyle::Auto,
        };
        let mark = self.layout_shared(end, std::slice::from_ref(run), &plain);
        let own = mark.lines.first().map_or(0.0, |l| l.width);
        let room = width - line.inset[0] - line.inset[1];
        let start = line.range.start.min(text.len());
        let all = &text[start..line.range.end.clamp(start, text.len())];
        let whole = &text[start..ends(text, runs, start, start + all.len())];
        let mut glyphs = p.glyphs[line.glyphs.clone()].to_vec();
        let mut last = line.clone();
        let mut kept = whole.len();
        if line.width + own > room + SLACK {
            let set = ParagraphParams {
                width: Some((room - own).max(0.0)),
                wrap: true,
                metrics: LineMetrics {
                    trim: LineTrim {
                        start: params.metrics.trim.start.filter(|_| p.lines.len() == 1),
                        end: None,
                    },
                    ..params.metrics
                },
                ..plain
            };
            let less = self.before(whole, start, runs, &set, params);
            // How far each of its glyphs goes from where it was laid out alone.
            let ascent = match &less {
                Some(p) => p.lines[0].baseline - p.lines[0].top,
                None => params.metrics.strut.map_or(0.0, |s| s.above),
            };
            last.baseline = line.top + ascent;
            match less {
                Some(q) => {
                    let l = &q.lines[0];
                    let (x, y) = (line.x - l.x, last.baseline - l.baseline);
                    glyphs.clear();
                    glyphs.extend(q.glyphs[l.glyphs.clone()].iter().map(|g| Glyph {
                        x: g.x + x,
                        y: g.y + y,
                        cluster: g.cluster + start as u32,
                        ..*g
                    }));
                    (last.width, last.height) = (l.width, l.height);
                    kept = l.range.end.min(whole.len());
                }
                None => {
                    glyphs.clear();
                    last.width = 0.0;
                    last.height = params.metrics.strut.map_or(0.0, |s| s.above + s.below);
                    kept = 0;
                }
            }
        }
        if whole.is_empty()
            && all.chars().all(|c| BREAKS.contains(&c))
            && let Some(strut) = params.metrics.strut
            && (params.metrics.trim.start.is_none() || p.lines.len() > 1)
        {
            // A line of only a break ends up with nothing of its text on it.
            last.baseline = line.top + strut.above;
            last.height = strut.above + strut.below;
        }
        let stop = ends(text, runs, start, start + kept);
        let (from, to) = (last.x - 0.01, last.x + last.width + 0.01);
        glyphs.retain(|g| {
            if (g.cluster as usize) < stop {
                return true;
            }
            // A space that's kept from collapsing takes room in the line; others are past it already.
            if g.x >= from && g.x + g.advance <= to {
                last.width -= g.advance;
                last.x += if last.rtl { g.advance } else { 0.0 };
            }
            false
        });
        let base = mark.lines.first().map_or(0.0, |l| l.baseline);
        // Kerned with the letter before it, as it is where it's written in the text.
        let kern = self.kern(&text[start..stop.max(start)], start, runs, (end, run), &plain);
        let own = own + kern;
        let (before, x) = if last.rtl {
            (own, last.x)
        } else {
            (0.0, last.x + last.width + kern)
        };
        glyphs.iter_mut().for_each(|g| g.x += before);
        // Past the text's end, so it's in no element of it.
        let marks = mark.glyphs.iter().map(|g| Glyph {
            x: g.x + x,
            y: g.y - base + last.baseline,
            cluster: text.len() as u32,
            ..*g
        });
        if last.rtl {
            glyphs.splice(0..0, marks);
        } else {
            glyphs.extend(marks);
        }
        last.width += own;
        last.range = start..stop.max(start);

        let mut out = p.clone();
        out.id = paragraph_id();
        out.one_style = false;
        out.glyphs.truncate(line.glyphs.start);
        out.glyphs.extend(glyphs);
        last.glyphs = line.glyphs.start..out.glyphs.len();
        out.height += last.height - line.height;
        *out.lines.last_mut().expect("a last line") = last;
        out
    }

    /// `whole`, a paragraph [`TextEngine::ended`] made of `text` laid out as `params` has it, with its lines balanced: in the
    /// narrowest width that keeps as much of the text in as many lines.
    pub(crate) fn ended_balanced(
        &mut self,
        whole: Paragraph,
        text: &str,
        runs: &[TextRun],
        params: &ParagraphParams,
        end: (&str, &TextRun),
    ) -> Paragraph {
        let n = whole.lines.len();
        let (Some(width), true) = (params.width, (2..=BALANCED_LINES).contains(&n)) else {
            return whole;
        };
        let kept = |p: &Paragraph| p.lines.last().map_or(0, |l| ends(text, runs, 0, l.range.end));
        let all = kept(&whole);
        // A word that fits isn't broken to balance the lines.
        let mut params = *params;
        if params.break_words == BreakWords::Overflowing {
            params.break_words = BreakWords::Never;
            if self.layout_around(text, runs, &params, &[]).content_width > width + SLACK {
                return whole;
            }
        }
        let total: f32 = whole.lines.iter().map(|l| l.width).sum();
        // Between a width that keeps it all and one that doesn't, halved toward the one that does.
        let (mut fails, mut works) = ((total / n as f32 - 1.0).max(0.0), width);
        let mut best = whole;
        for _ in 0..8 {
            let mid = 0.5 * (fails + works);
            let at = ParagraphParams {
                width: Some(mid),
                max_lines: Some(n as u16),
                ..params
            };
            let p = self.layout_around(text, runs, &at, &[]);
            let p = self.ended(&p, text, runs, &at, end);
            let fits = p.lines.iter().all(|l| l.width <= mid + SLACK);
            if p.lines.len() == n && fits && kept(&p) >= all {
                works = mid;
                let content_width = best.content_width;
                best = p;
                best.content_width = best.content_width.max(content_width);
            } else {
                fails = mid;
            }
        }
        best
    }

    /// How much nearer to `text`'s last letter `end` goes, set in `run`, than it would after nothing (less than zero):
    /// `text` starts at byte `start` of what `runs` are of.
    fn kern(
        &mut self,
        text: &str,
        start: usize,
        runs: &[TextRun],
        (end, run): (&str, &TextRun),
        plain: &ParagraphParams,
    ) -> f32 {
        let stop = start + text.len();
        let Some(last) = runs.iter().find(|r| r.range.start < stop && stop <= r.range.end) else {
            return 0.0;
        };
        // Letters of another font or size, or in an element with an edge there, aren't set together with it.
        let edge = if last.range.end == stop { last.edges[1] } else { 0.0 };
        if (last.font, last.size, last.inline_box.is_none(), edge) != (run.font, run.size, true, 0.0) {
            return 0.0;
        }
        // All of the run on the line, as a font may kern a digit or a mark by the script of the letters around it.
        let near = &text[last.range.start.max(start) - start..];
        let mut width = |text: &str| {
            let run = TextRun {
                range: 0..text.len(),
                edges: [0.0; 2],
                spaces: SpaceHandling::Preserve,
                ..run.clone()
            };
            let p = self.layout_shared(text, &[run], plain);
            p.lines.first().map_or(0.0, |l| l.width)
        };
        let both = [near, end].concat();
        width(&both) - width(near) - width(end)
    }

    /// The first line of `text`, which starts at byte `start` of what `runs` are of, in the width `set` has, or `None`
    /// when not even its first character fits. It's broken where `params` let its lines be, or, where the first such
    /// place is past the width, between characters.
    fn before(
        &mut self,
        text: &str,
        start: usize,
        runs: &[TextRun],
        set: &ParagraphParams,
        params: &ParagraphParams,
    ) -> Option<Arc<Paragraph>> {
        let mut own = Few::default();
        clip(runs, start..start + text.len(), start, 0, &mut own);
        let anywhere = params.break_words == BreakWords::Anywhere;
        for each in [false, true] {
            if !each && (!params.wrap || anywhere) {
                continue;
            }
            let break_words = if each { BreakWords::Anywhere } else { BreakWords::Never };
            if each {
                own.iter_mut().for_each(|r| r.spacing.nowrap = false);
            }
            let p = self.layout_around(text, &own, &ParagraphParams { break_words, ..*set }, &[]);
            let fits = |l: &Line| l.width <= set.width.unwrap_or(0.0) + SLACK;
            if p.lines.first().is_some_and(fits) {
                return Some(p);
            }
        }
        None
    }
}

/// Adds the parts of `runs` in bytes `within` of their text to `out`, moved back `back` bytes, their styles counted
/// from `styles`.
pub(crate) fn clip(runs: &[TextRun], within: Range<usize>, back: usize, styles: u32, out: &mut Few<TextRun>) {
    for r in runs {
        let range = r.range.start.max(within.start)..r.range.end.min(within.end);
        if range.start >= range.end {
            continue;
        }
        let mut edges = r.edges;
        if range.start > r.range.start {
            edges[0] = 0.0;
        }
        if range.end < r.range.end {
            edges[1] = 0.0;
        }
        out.push(TextRun {
            range: range.start - back..range.end - back,
            edges,
            style: r.style + styles,
            ..r.clone()
        });
    }
}
