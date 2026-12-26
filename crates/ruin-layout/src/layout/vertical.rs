//! Vertical text: a leaf's lines laid out across its frame, as any are, then turned onto the page (see
//! [`TextLayout::turn`]), with the glyphs that stand upright placed on the page as they are.

use crate::style::computed::{TextCombine, TextOrientation};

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
        let mut t = TextLayout {
            owner: leaf.owner,
            rect,
            content: leaf.content.clone().into(),
            paragraph: paragraph.into(),
            align,
            align_width: across.w + 1e-3,
            frame,
            upright: Vec::new(),
        };
        // Sideways writing modes turn every glyph.
        let sideways = self.styles.get(t.owner).is_some_and(|s| s.writing_mode.is_sideways());
        if !sideways {
            t.upright = self.upright(&t);
        }
        match self.out.texts.get_mut(index) {
            Some(old) => *old = t,
            None => self.out.texts.push(t),
        }
        index
    }

    /// The glyphs of vertical text `t` that stand upright, and where: by their run's `text-orientation`
    /// (`mixed` stands those of scripts written upright, such as Han, kana and Hangul), and the runs of
    /// `text-combine-upright: all` together in one em. An upright glyph is centered across its line, on its
    /// central baseline, and down the room its advance takes.
    fn upright(&self, t: &TextLayout) -> Vec<Upright> {
        let p = &*t.paragraph;
        let text = &t.content.text;
        let mut out = Vec::new();
        for line in &p.lines {
            let shift = t.shift(line);
            let glyphs = line.glyphs.clone();
            let mut k = glyphs.start;
            while k < glyphs.end {
                let g = p.glyphs[k];
                let Some(style) = t
                    .content
                    .run_styles
                    .get(g.style as usize)
                    .and_then(|r| self.styles.get(r.node))
                else {
                    k += 1;
                    continue;
                };
                // Combined text: every glyph of the run on this line, one cell.
                let combined = style.text_combine == TextCombine::All;
                let ch = text.get(g.cluster as usize..).and_then(|s| s.chars().next());
                let end = if combined {
                    k + p.glyphs[k..glyphs.end]
                        .iter()
                        .take_while(|h| h.style == g.style)
                        .count()
                } else {
                    let upright = match style.text_orientation {
                        TextOrientation::Upright => true,
                        TextOrientation::Sideways => false,
                        TextOrientation::Mixed => ch.is_some_and(stands_upright),
                    };
                    if !upright {
                        k += 1;
                        continue;
                    }
                    k + 1
                };
                let first = p.glyphs[k];
                let last = p.glyphs[end - 1];
                let (start, stop) = (first.x.min(last.x), first.x.max(last.x) + last.advance);
                let width = stop - start;
                let (ascent, descent, _) = self.engine.metrics(first.font);
                let em = first.size;
                let scale = if combined && width > em { em / width } else { 1.0 };
                // The column's middle, on the page: the central baseline, between the em box's top and bottom.
                let central = first.y - 0.5 * (ascent - descent) * em;
                let (cx, cy) = t.to_page(start + shift + 0.5 * width, central);
                let mut baseline = cy + 0.5 * (ascent - descent) * em * scale;
                // Without the font's vertical forms, the comma and full stop that sit at the bottom left of
                // their cell across sit at its top right down.
                let mut cx = cx;
                if !combined && ch.is_some_and(|c| matches!(c, '\u{3001}' | '\u{3002}' | '\u{FF0C}' | '\u{FF0E}')) {
                    cx += 0.5 * em;
                    baseline -= 0.5 * em;
                }
                for (j, h) in p.glyphs[k..end].iter().enumerate() {
                    out.push(Upright {
                        glyph: (k + j) as u32,
                        x: cx + (h.x - start - 0.5 * width) * scale,
                        y: baseline,
                        scale,
                    });
                }
                k = end;
            }
        }
        out.sort_unstable_by_key(|u| u.glyph);
        out
    }
}

/// Whether `text-orientation: mixed` stands character `c` upright: those Unicode gives a vertical orientation
/// of upright (`U`, and `Tu`, upright with a vertical form where a font has one), as their scripts are written
/// (Han, kana, Hangul, Bopomofo, Yi and their symbols, fullwidth forms, emoji). The brackets, dashes and long
/// vowel mark among them turn with the line (`Tr`).
pub(crate) fn stands_upright(c: char) -> bool {
    let c = c as u32;
    match c {
        // CJK brackets, the wave dash and the like, which turn.
        0x3008..=0x3011 | 0x3014..=0x301F | 0x3030 | 0x30A0 | 0x30FC => false,
        0xFF08 | 0xFF09 | 0xFF0D | 0xFF1A | 0xFF1B | 0xFF1C..=0xFF1E | 0xFF3B | 0xFF3D | 0xFF3F => false,
        0xFF5B..=0xFF60 | 0xFFE3 => false,
        // Halfwidth forms turn.
        0xFF61..=0xFFDF => false,
        0x00A7 | 0x00A9 | 0x00AE | 0x00B1 | 0x00BC..=0x00BE | 0x00D7 | 0x00F7 => true,
        0x1100..=0x11FF
        | 0x2E80..=0x2FFF
        | 0x3000..=0x303F
        | 0x3040..=0x30FF
        | 0x3100..=0x318F
        | 0x3190..=0x31FF
        | 0x3200..=0x33FF
        | 0x3400..=0x4DBF
        | 0x4DC0..=0x4DFF
        | 0x4E00..=0x9FFF
        | 0xA000..=0xA4CF
        | 0xA960..=0xA97F
        | 0xAC00..=0xD7FF
        | 0xF900..=0xFAFF
        | 0xFE10..=0xFE1F
        | 0xFE30..=0xFE4F
        | 0xFF00..=0xFFEF
        | 0x1F000..=0x1FAFF
        | 0x20000..=0x3FFFF => true,
        _ => false,
    }
}
