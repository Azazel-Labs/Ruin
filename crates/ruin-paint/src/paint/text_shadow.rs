//! Retained text-shadow slots and their inherited animation tracks.

use super::*;
use crate::style::transition::{AnimatedValue, filter::FilterValue, shadow};

/// The most CSS pixels a letter and its blur may take, across, for its shadow to be a mask of its own: past it, the
/// run's shadow is a filter over its letters, which is worked out where it shows, however big they are.
pub(crate) const MOST_MASK: f32 = 512.0;

impl Builder<'_> {
    fn shadow_count(&self, node: NodeId, style: &ComputedStyle) -> usize {
        self.text_shadow_track(node).map_or(style.text_shadow.len(), |k| {
            shadow::lists(&self.media.tracks[k]).map(<[_]>::len).max().unwrap_or(0)
        })
    }

    fn shadow_slot(
        &mut self,
        node: NodeId,
        style: &ComputedStyle,
        slot: usize,
        first_cmd: usize,
        size: f32,
    ) -> Option<(Color, [f32; 2], f32, bool)> {
        if let Some(k) = self.text_shadow_track(node) {
            let track = lower(&self.media.tracks[k], slot, [1.0, 0.0, 0.0, 1.0]);
            let AnimatedValue::Filters(values) = &track.to else {
                unreachable!()
            };
            self.text_runs.push(TextRun::TextShadow {
                node,
                command: (self.cmds.len() - first_cmd) as u32,
                slot: slot as u32,
            });
            self.cmds.push(Cmd::PushFilter(computed_filter_steps(values)));
            Some((Color::rgba(1.0, 1.0, 1.0, 1.0), [0.0; 2], 0.0, true))
        } else {
            let s = style.text_shadow.get(slot)?;
            let color = s.color.resolve(style.color);
            if color.is_transparent() {
                return None;
            }
            let ctx = self.ctx(style);
            let (offset, sigma) = ([px(s.x, &ctx), px(s.y, &ctx)], px(s.blur, &ctx).max(0.0) / 2.0);
            if size + 6.0 * sigma <= MOST_MASK {
                return Some((color, offset, sigma, false));
            }
            // The letters are where their shadow goes: a filter's own offset isn't turned with the text.
            self.cmds.push(Cmd::PushFilter(Arc::from([FilterStep::ShadowOnly {
                offset: [0.0; 2],
                sigma,
                color,
            }])));
            Some((Color::rgba(1.0, 1.0, 1.0, 1.0), offset, 0.0, true))
        }
    }
    /// The shadows of text `t`, or of these of its `glyphs`, under all of it: each glyph run's shadows, the last first
    /// since the first is on top, drawn even where the text's color is transparent.
    pub(crate) fn text_shadows(
        &mut self,
        t: &TextLayout,
        glyphs: Option<&[Range<usize>]>,
        cuts: &[Cut],
        first_cmd: usize,
        fades: &mut Fades,
    ) {
        let p = &t.paragraph;
        let (ox, oy) = self.text_at(t);
        let styles = self.styles;
        let (media, tree, animated) = (self.media, self.tree, self.animates(Animatable::TextShadow));
        let style_of = |s: u32| {
            let node = t.node_of(s)?;
            styles.get(node).filter(|st| {
                st.visibility == Visibility::Visible
                    && (!st.text_shadow.is_empty() || animated && media.text_shadow_track(tree, styles, node).is_some())
            })
        };
        if !t
            .content
            .run_styles
            .iter()
            .enumerate()
            .any(|(s, _)| style_of(s as u32).is_some())
        {
            return;
        }
        let mut line = 0;
        let mut shift = p.lines.first().map_or(0.0, |l| t.shift(l));
        for (i, j) in glyph_runs_of(p, glyphs) {
            let first = p.glyphs[i];
            let (Some(style), Some(node)) = (style_of(first.style), t.node_of(first.style)) else {
                continue;
            };
            let skew = if t.content.run_styles[first.style as usize].synthetic_italic {
                ITALIC_SKEW
            } else {
                0.0
            };
            self.fade_to(t, fades, Some(node), first_cmd);
            let from = (line, shift);
            let size = first.size * self.engine.drawn(first.font).1;
            for slot in (0..self.shadow_count(node, style)).rev() {
                let Some((color, offset, blur, filtered)) = self.shadow_slot(node, style, slot, first_cmd, size) else {
                    continue;
                };
                (line, shift) = from;
                let positions = p.glyphs[i..j].iter().enumerate().filter_map(|(k, g)| {
                    while line + 1 < p.lines.len() && i + k >= p.lines[line].glyphs.end {
                        line += 1;
                        shift = t.shift(&p.lines[line]);
                    }
                    (!Cut::hides(cuts, line, i + k)).then_some(GlyphPos {
                        glyph: g.glyph,
                        x: g.x + shift,
                        y: g.y,
                    })
                });
                let origin = [ox + offset[0], oy + offset[1]];
                self.push_glyphs(first.font, first.size, color, [skew, blur], origin, positions);
                if let Some(Cmd::Glyphs { mask, .. }) = self.cmds.last_mut() {
                    // Big ones are drawn as the text is, from their fields and pictures: the filter colors them.
                    *mask = !filtered || size <= MOST_MASK;
                }
                if filtered {
                    self.cmds.push(Cmd::PopFilter);
                }
            }
        }
        for c in cuts {
            let ends = p.lines[c.line].glyphs.end;
            if glyphs.is_some_and(|g| !g.iter().any(|r| r.contains(&(ends - 1)))) {
                continue;
            }
            let (Some(style), Some(node)) = (style_of(c.style), t.node_of(c.style)) else {
                continue;
            };
            self.fade_to(t, fades, Some(node), first_cmd);
            let skew = self.skew(t, c.style);
            let Some(&crate::text::Glyph { font, size, .. }) = c.ellipsis.glyphs.first() else {
                continue;
            };
            let drawn = size * self.engine.drawn(font).1;
            for slot in (0..self.shadow_count(node, style)).rev() {
                let Some((color, offset, blur, filtered)) = self.shadow_slot(node, style, slot, first_cmd, drawn)
                else {
                    continue;
                };
                let origin = [ox + offset[0], oy + offset[1]];
                self.push_glyphs(font, size, color, [skew, blur], origin, c.glyphs());
                if let Some(Cmd::Glyphs { mask, .. }) = self.cmds.last_mut() {
                    // Big ones are drawn as the text is, from their fields and pictures: the filter colors them.
                    *mask = !filtered || drawn <= MOST_MASK;
                }
                if filtered {
                    self.cmds.push(Cmd::PopFilter);
                }
            }
        }
    }
}

/// One shadow list entry as a retained shadow-only filter. The source glyphs stay white and unblurred.
fn lower(track: &Track, slot: usize, orientation: [f32; 4]) -> Track {
    let mut t = shadow::item_track(track, slot);
    let value = |v: &AnimatedValue| {
        let AnimatedValue::ShadowItem(item) = v else {
            unreachable!()
        };
        let s = item.value;
        AnimatedValue::Filters(Arc::from([FilterValue::ShadowOnly {
            offset: [
                orientation[0] * s.x + orientation[2] * s.y,
                orientation[1] * s.x + orientation[3] * s.y,
            ],
            sigma: s.blur / 2.0,
            color: if item.present { s.color } else { Color::TRANSPARENT },
        }]))
    };
    t.from = value(&t.from);
    t.to = value(&t.to);
    if let Some(a) = &mut t.animation {
        let a = Arc::make_mut(a);
        a.stops = a
            .stops
            .iter()
            .map(|s| crate::style::animation::Stop {
                value: value(&s.value),
                ..s.clone()
            })
            .collect();
    }
    t.property = Animatable::Filter;
    t
}

pub(crate) fn attach(
    list: &mut DisplayList,
    index: &PaintIndex,
    tree: &Tree,
    styles: &Styles,
    media: &Media,
    bindings: &mut Vec<(u32, u32)>,
) {
    if !media.tracks.iter().any(|t| t.property == Animatable::TextShadow) {
        return;
    }
    let mut lowered = FastMap::default();
    // Blur passes use device axes. Rotate/shear the text's offsets into those axes, leaving the
    // scalar device scale to the renderer. Translation is already in the glyph source.
    let mut transforms = vec![vector::IDENTITY];
    let mut orientations = FastMap::default();
    for (at, cmd) in list.cmds.iter().enumerate() {
        match cmd {
            Cmd::PushTransform(m) => transforms.push(vector::concat(transforms.last().expect("root transform"), m)),
            Cmd::PopTransform => {
                if transforms.len() > 1 {
                    transforms.pop();
                }
            }
            Cmd::PushFilter(_) => {
                let m = transforms.last().expect("root transform");
                let scale = vector::max_scale(m);
                orientations.insert(
                    at,
                    if scale > 0.0 {
                        [m[0] / scale, m[1] / scale, m[2] / scale, m[3] / scale]
                    } else {
                        [0.0; 4]
                    },
                );
            }
            _ => {}
        }
    }
    for (text, runs) in index.run_ranges.iter().enumerate() {
        if *runs == STALE_RUNS {
            continue;
        }
        let Some(range) = index.text_cmds(text) else { continue };
        for run in &index.text_runs[runs.start as usize..runs.end as usize] {
            let &TextRun::TextShadow { node, command, slot } = run else {
                continue;
            };
            let Some(k) = media.text_shadow_track(tree, styles, node) else {
                continue;
            };
            let command = range.start + command as usize;
            let orientation = orientations[&command];
            let at = *lowered
                .entry((k, slot, orientation.map(f32::to_bits)))
                .or_insert_with(|| {
                    let at = list.tracks.len() as u32;
                    list.tracks.push(lower(&media.tracks[k], slot as usize, orientation));
                    at
                });
            bindings.push((command as u32, at));
        }
    }
}
