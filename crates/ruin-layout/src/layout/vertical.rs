//! Vertical text: a leaf's lines laid out across its frame, as any are, then turned onto the page (see
//! [`TextLayout::turn`]), with the glyphs that stand upright placed on the page as they are.

use crate::text::{Form, Glyph, Standing, takes_share};
use ruin_css::sort::Sort as _;

use super::*;

impl Walk<'_> {
    /// Lays out leaf `i`'s text, whose lines run down the page in `frame`, in `rect` on the page, and records it
    /// (at index `at` of the texts, or after them); with `fit`, the rect is as wide as the lines, from its
    /// block-start side.
    pub(crate) fn vertical_text(
        &mut self,
        i: usize,
        mut rect: Rect,
        fit: bool,
        at: Option<usize>,
        frame: Frame,
    ) -> usize {
        let index = at.unwrap_or(self.texts);
        if at.is_none() {
            self.texts += 1;
        }
        let leaf = &mut self.leaves[i];
        leaf.read = index as u32;
        leaf.walked = Walked::text(index as u32, rect);
        // Across its frame, its lines are as long as the rect is tall.
        let across = Rect::new(0.0, 0.0, rect.h, rect.w);
        let (paragraph, align) = leaf.paragraph(self.engine, across);
        if fit {
            if frame == Frame::Rl {
                rect.x += rect.w - paragraph.height;
            }
            rect.w = paragraph.height;
        }
        let paragraph = if frame == Frame::Lr {
            Arc::new(paragraph.flip_lines())
        } else {
            paragraph
        };
        let moved = leaf.moved(across.w);
        let mut t = TextLayout {
            owner: leaf.owner,
            rect,
            content: leaf.content.clone().into(),
            paragraph: paragraph.into(),
            align,
            align_width: across.w + 1e-3,
            frame,
            upright: Uprights::default(),
        };
        t.upright = Uprights::of(self.upright(&t), moved);
        match self.out.texts.get_mut(index) {
            Some(old) => *old = t,
            None => self.out.texts.push(t),
        }
        index
    }

    /// The glyphs of vertical text `t` that stand upright, and where, by how their run's characters stand
    /// ([`Standing`](crate::text::Standing)): each centered across its line, down the room its height takes, and the
    /// combined runs' together in one em.
    fn upright(&mut self, t: &TextLayout) -> Vec<Upright> {
        let p = &*t.paragraph;
        let content = &*t.content;
        let mut out = Vec::new();
        if content.runs.iter().all(|r| r.spacing.standing == Standing::Along) {
            return out;
        }
        for line in &p.lines {
            let shift = t.shift(line);
            let end = line.glyphs.end;
            let mut k = line.glyphs.start;
            while k < end {
                let g = p.glyphs[k];
                // The glyphs of its cluster: a letter and its marks.
                let cluster = |k: usize| {
                    let c = p.glyphs[k].cluster;
                    p.glyphs[k..end].iter().take_while(|h| h.cluster == c).count()
                };
                let first = k;
                k += cluster(k);
                let char_at = |g: &Glyph| content.text.get(g.cluster as usize..).and_then(|s| s.chars().next());
                let (Some(run), Some(c)) = (content.runs.iter().find(|r| r.style == g.style), char_at(&g)) else {
                    continue;
                };
                // A soft hyphen a line breaks at is drawn as the run's hyphen.
                let c = match run.spacing.hyphen {
                    Some(h) if c == '\u{ad}' => self.engine.hyphen_in(g.font, h),
                    _ => c,
                };
                let standing = run.spacing.standing;
                if g.glyph == crate::text::INLINE_BOX || !self.engine.stands(g.font, c, standing) {
                    continue;
                }
                let central = self.engine.central_baseline(run.font, g.y, g.size);
                if standing != Standing::Combined {
                    let (x, y) = self.engine.stand_at(&g, c, t.to_page(g.x + shift, central));
                    out.extend((first..k).map(|j| {
                        let h = p.glyphs[j];
                        Upright {
                            glyph: j as u32,
                            x: x + h.x - g.x,
                            y: y + h.y - g.y,
                            scale: 1.0,
                        }
                    }));
                    continue;
                }
                // Combined text: every glyph of the run on this line, one cell.
                while k < end && p.glyphs[k].style == g.style {
                    k += cluster(k);
                }
                let count = content
                    .runs
                    .iter()
                    .find(|r| r.range.contains(&(g.cluster as usize)))
                    .and_then(|r| content.text.get(r.range.clone()))
                    .map_or(0, |s| s.chars().filter(|&c| takes_share(c)).count());
                let form = Form::combined(count);
                // As wide as they are across the page, side by side, squeezed into the cell if that's wider.
                let mut pen = 0.0;
                let mut places = Vec::with_capacity(k - first);
                let mut j = first;
                while j < k {
                    let h = p.glyphs[j];
                    let n = cluster(j);
                    places.extend((j..j + n).map(|m| (m, pen + p.glyphs[m].x - h.x, p.glyphs[m].y - h.y)));
                    pen += char_at(&h).map_or(0.0, |c| self.engine.formed(h.font, c, form).wide) * h.size;
                    j += n;
                }
                let em = g.size;
                let scale = if pen > em { em / pen } else { 1.0 };
                let (cx, cy) = t.to_page(g.x + shift + 0.5 * em, central);
                let (ascent, descent, _) = self.engine.metrics(g.font);
                let baseline = cy + 0.5 * (ascent - descent) * em;
                out.extend(places.into_iter().map(|(j, x, y)| Upright {
                    glyph: j as u32,
                    x: cx + (x - 0.5 * pen) * scale,
                    y: baseline + y,
                    scale,
                }));
            }
        }
        out.order_by_key(|u| u.glyph);
        out
    }
}
