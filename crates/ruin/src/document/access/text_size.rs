//! Whether a page still works with the text as big as someone set it: `ruin check --text-size 2` lays it out both ways.

use std::collections::{HashMap, HashSet};

use crate::document::{Diagnostic, Document, EnvVariables, NodeId, Rect, Viewport};
use crate::layout::TextLayout;
use crate::style::computed::{ComputedStyle, Position, Visibility};

/// A text of the page: its element, and which of that element's texts it is.
type Key = (NodeId, usize);

/// What cuts a text off.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Cut {
    /// The box of this element.
    By(NodeId),
    /// The page's top or left edge, or for a fixed box any of the screen's: nothing scrolls there.
    Edge,
}

/// A text as it's laid out.
struct Laid {
    key: Key,
    /// Where the letters of each line show, on the page.
    lines: Vec<Rect>,
    cut: Option<Cut>,
    /// The start of its words, for a message.
    words: String,
}

/// The page's texts at one size.
#[derive(Default)]
struct Looked {
    texts: Vec<Laid>,
    /// The size of each element's text, and of the elements it's in.
    sizes: HashMap<NodeId, f32>,
    /// The elements with text of their own.
    own: Vec<NodeId>,
}

/// How far over an edge counts, in pixels: what rounding and a letter's own overhang come to.
const SLACK: f32 = 1.5;

impl Document {
    /// Warnings for what goes wrong when someone has their system's text set `scale` times its usual size, 2 say, which is
    /// what WCAG 2.2 asks a page to stand (1.4.4): text that doesn't follow the setting (`text-size-ignored`), text that a
    /// box or the page's edge cuts off then (`text-cut-off`), and text drawn over other text (`text-overlaps`). What
    /// is so at the usual size too isn't told of.
    ///
    /// It lays the page out at `viewport` at both sizes, by `env(preferred-text-scale)`, and leaves the page as it was,
    /// to be updated again. It judges what the page shows now: put it in each state to check.
    pub fn text_size_lints(&mut self, viewport: Viewport, scale: f32) -> Vec<Diagnostic> {
        let (env, time) = (self.env_variables(), self.time());
        let usual = self.at_text_size(viewport, 1.0);
        let big = self.at_text_size(viewport, scale);
        let mut out = Alike::default();
        self.ignored(&usual, &big, scale, &mut out);
        Self::cut_off(&usual, &big, scale, &mut out);
        self.overlapping(&usual, &big, scale, &mut out);
        self.set_env_variables(env);
        self.set_time(time);
        out.told(self)
    }

    /// The page's texts when the user's text size is `scale` times the usual one.
    fn at_text_size(&mut self, viewport: Viewport, scale: f32) -> Looked {
        let env = self.env_variables();
        self.set_env_variables(EnvVariables {
            text_scale: scale,
            ..env
        });
        self.update(viewport);
        // A size that changes over time is there once its transition is over.
        let drawn = self
            .media
            .tracks
            .iter()
            .filter(|t| t.animation.is_none())
            .map(|t| t.end());
        let over = drawn
            .chain(self.media.properties.iter().map(|t| t.end()))
            .fold(self.time(), f64::max);
        if over > self.time() {
            self.set_time(over);
            self.update(viewport);
        }
        let mut looked = Looked::default();
        let Some((frame, _)) = self.current.as_ref() else {
            return looked;
        };
        let screen = Rect::new(0.0, 0.0, frame.layout.size.0, frame.layout.size.1);
        let mut count: HashMap<NodeId, usize> = HashMap::new();
        for t in &frame.layout.texts {
            let n = count.entry(t.owner).or_default();
            let key = (t.owner, *n);
            *n += 1;
            let shown = |n: NodeId| frame.styles.get(n).is_some_and(|s| s.visibility == Visibility::Visible);
            let runs = t.content.runs.iter().filter(|r| r.inline_box.is_none());
            let mut largest = 0f32;
            for r in runs {
                let Some(node) = t.node_of(r.style).filter(|&n| shown(n)) else {
                    continue;
                };
                if t.content.text[r.range.clone()].trim().is_empty() {
                    continue;
                }
                largest = largest.max(r.size);
                looked.sizes.insert(node, r.size);
                looked.own.push(node);
                for a in self.tree.ancestors(node) {
                    let Some(style) = frame.styles.get(a) else { break };
                    if looked.sizes.insert(a, style.font_size).is_some() {
                        break;
                    }
                }
            }
            if largest == 0.0 {
                continue;
            }
            let mut lines = letters(t, largest);
            let cut = self
                .cuts(t, &mut lines, screen)
                .or_else(|| t.paragraph.clamped.then_some(Cut::By(t.owner)));
            let words = t.content.text.split_whitespace().collect::<Vec<_>>().join(" ");
            looked.texts.push(Laid {
                key,
                lines,
                cut,
                words: crate::document::tree::clip(&words, 30),
            });
        }
        looked
    }

    /// What cuts `lines` of `t` off, if something does: they're left as what shows of them. What a box can be scrolled to
    /// isn't cut off by it.
    fn cuts(&self, t: &TextLayout, lines: &mut Vec<Rect>, screen: Rect) -> Option<Cut> {
        let (frame, _) = self.current.as_ref()?;
        let mut cut = None;
        let mut fixed = false;
        // What's left of a line once `within` clips it, across and down as `axes` says.
        let mut clip = |lines: &mut Vec<Rect>, within: Rect, axes: [bool; 2], by: Option<Cut>| {
            for r in lines.iter_mut() {
                let over = |a: f32, b: f32, from: f32, to: f32| a < from - SLACK || b > to + SLACK;
                if axes[0] && over(r.x, r.right(), within.x, within.right())
                    || axes[1] && over(r.y, r.bottom(), within.y, within.bottom())
                {
                    cut = cut.or(by);
                }
                let (mut x0, mut y0, mut x1, mut y1) = (r.x, r.y, r.right(), r.bottom());
                if axes[0] {
                    (x0, x1) = (x0.max(within.x), x1.min(within.right()));
                }
                if axes[1] {
                    (y0, y1) = (y0.max(within.y), y1.min(within.bottom()));
                }
                *r = Rect::new(x0, y0, x1 - x0, y1 - y0);
            }
            lines.retain(|r| r.w > 0.0 && r.h > 0.0);
        };
        for a in self.holders(&frame.layout, t.owner) {
            let (Some(style), Some(b)) = (frame.styles.get(a), frame.layout.box_of(a)) else {
                continue;
            };
            fixed |= style.position == Position::Fixed;
            // The page's own box, or the body's, hands its overflow to the page, which scrolls.
            if self
                .tree
                .node(a)
                .parent()
                .is_none_or(|p| self.tree.node(p).parent().is_none())
            {
                continue;
            }
            let axes = style.clip_axes();
            let scrolls = [style.overflow_x, style.overflow_y].map(|o| o.user_scrolls());
            let held = [0, 1].map(|i| axes[i] && !scrolls[i]);
            clip(lines, b.padding_box(), held, Some(Cut::By(a)));
            clip(lines, b.padding_box(), scrolls, None);
        }
        if fixed {
            clip(lines, screen, [true; 2], Some(Cut::Edge));
        } else {
            // The page scrolls down and right.
            let far = Rect::new(0.0, 0.0, f32::MAX, f32::MAX);
            clip(lines, far, [true; 2], Some(Cut::Edge));
        }
        cut
    }

    fn ignored(&self, usual: &Looked, big: &Looked, scale: f32, out: &mut Alike) {
        let grew = |n: &NodeId| match (usual.sizes.get(n), big.sizes.get(n)) {
            // Some of the way counts: a page may well let headings grow less.
            (Some(a), Some(b)) => (b - a) * (scale - 1.0).signum() > a * 0.02,
            _ => true,
        };
        if scale == 1.0 {
            return;
        }
        let nodes = &big.own;
        let Some(&first) = nodes.first() else { return };
        if nodes.iter().all(|n| !grew(n)) {
            let top = self
                .tree
                .ancestors(first)
                .filter(|&n| self.tree.node(n).source.is_some())
                .last();
            out.add(
                top.unwrap_or(first),
                "text-size-ignored",
                "no text on this page follows the size the user set their system's text to".into(),
                "`:root { font-size: calc(16px * env(preferred-text-scale)) }`, with the other sizes in `rem` or `em`, has it grow; `<link rel=\"stylesheet\" href=\"ruin:native\">` does it too",
            );
            return;
        }
        for &node in nodes {
            if grew(&node) {
                continue;
            }
            // The one that sets the size, as what's in it has it from there.
            let up = self
                .tree
                .ancestors(node)
                .take_while(|a| !grew(a) && big.sizes.contains_key(a));
            let top = up.last().unwrap_or(node);
            out.add(
                top,
                "text-size-ignored",
                format!(
                    "the {}px text in this keeps its size when the user sets their system's text to {scale} times its size, though the rest follows",
                    (big.sizes[&node] * 10.0).round() / 10.0
                ),
                "give `font-size`, here and in what's inside, in `rem` or `em` rather than `px`",
            );
        }
    }

    fn cut_off(usual: &Looked, big: &Looked, scale: f32, out: &mut Alike) {
        let before: HashSet<Key> = usual.texts.iter().filter(|t| t.cut.is_some()).map(|t| t.key).collect();
        for t in &big.texts {
            let Some(cut) = t.cut.filter(|_| !before.contains(&t.key)) else {
                continue;
            };
            let words = &t.words;
            match cut {
                Cut::By(node) => out.add(
                    node,
                    "text-cut-off",
                    format!("this box cuts off its text at {scale} times the usual text size: \"{words}\""),
                    "let it grow, with `min-height` for `height` or sizes in `rem`, let its text wrap, or let it scroll with `overflow: auto`",
                ),
                Cut::Edge => out.add(
                    t.key.0,
                    "text-cut-off",
                    format!("this text is off the edge of the screen at {scale} times the usual text size: \"{words}\""),
                    "keep it on the screen with a `max-width` or `max-height`, and let it wrap or scroll there",
                ),
            }
        }
    }

    fn overlapping(&self, usual: &Looked, big: &Looked, scale: f32, out: &mut Alike) {
        let before = self.overlaps(usual);
        let mut told = HashSet::new();
        for (a, b) in self.overlaps(big) {
            let (one, other) = (&big.texts[a], &big.texts[b]);
            let was = before.iter().any(|&(a, b)| {
                let (a, b) = (usual.texts[a].key, usual.texts[b].key);
                (a, b) == (one.key, other.key) || (b, a) == (one.key, other.key)
            });
            if was || !told.insert(b) {
                continue;
            }
            out.add(
                other.key.0,
                "text-overlaps",
                format!(
                    "at {scale} times the usual text size this text (\"{}\") is drawn over other text (\"{}\")",
                    other.words, one.words
                ),
                "let the boxes around both grow with their text: `min-height` for `height`, sizes in `rem`, and flex or grid rather than set places",
            );
        }
    }

    /// The texts whose letters are drawn over one another's, each pair by its places in `looked`, the first drawn first.
    fn overlaps(&self, looked: &Looked) -> Vec<(usize, usize)> {
        let mut lines: Vec<(usize, Rect)> = Vec::new();
        for (i, t) in looked.texts.iter().enumerate() {
            lines.extend(t.lines.iter().map(|&r| (i, r)));
        }
        lines.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
        let mut found = Vec::new();
        for (k, &(i, a)) in lines.iter().enumerate() {
            for &(j, b) in lines[k + 1..].iter().take_while(|(_, b)| b.y < a.bottom()) {
                let (w, h) = (
                    a.right().min(b.right()) - a.x.max(b.x),
                    a.bottom().min(b.bottom()) - b.y,
                );
                if i == j || w <= SLACK || h <= a.h.min(b.h) * 0.25 {
                    continue;
                }
                let pair = (i.min(j), i.max(j));
                let (one, other) = (looked.texts[i].key.0, looked.texts[j].key.0);
                // An inline block's text is in a line of what it's in.
                if self.tree.is_inside(one, other) || self.tree.is_inside(other, one) || self.panel_between(one, other)
                {
                    continue;
                }
                if !found.contains(&pair) {
                    found.push(pair);
                }
            }
        }
        found.sort_unstable();
        found
    }

    /// Whether one of two elements is in a panel over the page, such as a menu, that the other isn't in: with a background of
    /// its own, it hides what's under it, and isn't drawn over it by mistake.
    fn panel_between(&self, one: NodeId, other: NodeId) -> bool {
        let Some((frame, _)) = self.current.as_ref() else {
            return false;
        };
        let panel = |n: NodeId, without: NodeId| {
            std::iter::once(n).chain(self.tree.ancestors(n)).any(|a| {
                let over = |s: &ComputedStyle| {
                    matches!(s.position, Position::Absolute | Position::Fixed)
                        && s.background_color.resolve(s.color).a > 0.5
                };
                frame.styles.get(a).is_some_and(over) && !self.tree.is_inside(without, a)
            })
        };
        panel(one, other) || panel(other, one)
    }
}

/// Where the letters of each of `t`'s lines are on the page, whose largest are `size` pixels.
fn letters(t: &TextLayout, size: f32) -> Vec<Rect> {
    let line = |l: &crate::text::Line| {
        // From the top of a capital to the foot of a "p".
        let r = Rect::new(l.x + t.shift(l), l.baseline - size * 0.72, l.width, size * 0.92);
        let on_page = t.rect_to_page(r);
        Rect::new(on_page.x + t.rect.x, on_page.y + t.rect.y, on_page.w, on_page.h)
    };
    let lines = t.paragraph.lines.iter().filter(|l| l.width > 0.0);
    lines.map(line).collect()
}

/// What was found, each once for the elements that are alike: a list's rows, say.
#[derive(Default)]
struct Alike {
    found: Vec<(NodeId, &'static str, String, &'static str)>,
}

impl Alike {
    fn add(&mut self, node: NodeId, code: &'static str, message: String, help: &'static str) {
        if !self.found.iter().any(|f| f.0 == node && f.1 == code) {
            self.found.push((node, code, message, help));
        }
    }

    fn told(self, doc: &Document) -> Vec<Diagnostic> {
        // Elements are alike when their names and classes are.
        let kind = |node: NodeId| doc.tree.element(node).map(|e| (e.tag, e.classes.clone()));
        let mut out = Vec::new();
        let mut kinds: Vec<(&str, _, usize)> = Vec::new();
        let mut first = Vec::new();
        for (node, code, message, help) in self.found {
            // What Ruin adds to an element is told of at the element.
            let written = std::iter::once(node).chain(doc.tree.ancestors(node));
            let Some(node) = { written }.find(|&n| doc.tree.node(n).source.is_some()) else {
                continue;
            };
            let kind = kind(node);
            match kinds.iter_mut().find(|k| k.0 == code && k.1 == kind) {
                Some(k) => k.2 += 1,
                None => {
                    kinds.push((code, kind, 0));
                    first.push((node, code, message, help));
                }
            }
        }
        for ((node, code, mut message, help), (.., more)) in first.into_iter().zip(kinds) {
            if more > 0 {
                message += &format!(" (and {more} more like it)");
            }
            doc.lint(&mut out, node, code, message, help);
        }
        out
    }
}

#[cfg(test)]
mod tests;
