//! `position: relative` on inline elements: their text, with the boxes in it, is drawn away from where its lines have
//! it, and nothing else moves (CSS 2.2, 9.4.3). Lines are broken, sized and aligned as if it stayed. Then the leaf hands
//! out its paragraph with the glyphs moved, so whatever goes by its glyphs has them where they're drawn, and the text has
//! what it takes to find where they were (see [`TextLayout::moved`]).

use super::split::Open;
use super::*;
use crate::text::{Paragraph, paragraph_id};

/// An inline element with `position: relative` in a leaf's text, and how far its insets move it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Move {
    node: NodeId,
    /// Its bytes in the text.
    pub(crate) range: Range<usize>,
    /// Those of the leaf's floats and positioned boxes that are in it, by their place among them.
    floats: Range<usize>,
    /// `top`, `right`, `bottom` and `left`: `None` for `auto`.
    insets: [Option<LayoutValue>; 4],
    ctx: LengthCtx,
    /// How the lines of the block it's in go, and whether they start at the right.
    frame: Frame,
    rtl: bool,
}

/// Text moved off its line by an inline element's `position: relative`: see [`TextLayout::moved`].
#[derive(Clone, Debug, PartialEq)]
pub struct Moved {
    /// The inline element.
    pub node: NodeId,
    /// Its bytes in the text.
    pub range: Range<usize>,
    /// How far, in the paragraph: along its lines, and across them.
    pub by: (f32, f32),
}

impl Move {
    /// How far it moves its text in the paragraph of a block whose lines have `room`: along them, and across them.
    /// Percentages across them are of a height that isn't known, so they're `auto`.
    fn by(&self, room: f32) -> (f32, f32) {
        let vertical = self.frame.vertical();
        let px = |side: usize| {
            let along = side.is_multiple_of(2) == vertical;
            let value = self.insets[side]?;
            let share = match value {
                LayoutValue::Length { fraction, .. } => fraction != 0.0,
                LayoutValue::Number(_) => false,
                LayoutValue::Size(_) => true,
            };
            (along || !share).then(|| value.resolve(room, &self.ctx))?
        };
        // Where both sides say, it's the one that lines, or blocks, start at.
        let (from_right, from_bottom) = match self.frame {
            Frame::Page => (self.rtl, false),
            Frame::Rl => (true, self.rtl),
            Frame::Lr => (false, self.rtl),
            Frame::Up => (false, !self.rtl),
        };
        let either = |start: Option<f32>, end: Option<f32>, from_end: bool| {
            let end = end.map(|v| -v);
            if from_end { end.or(start) } else { start.or(end) }.unwrap_or(0.0)
        };
        let x = either(px(3), px(1), from_right);
        let y = either(px(0), px(2), from_bottom);
        // Off the page and into the paragraph: a quarter turn back (see `TextLayout::turn`).
        match self.frame {
            Frame::Page => (x, y),
            Frame::Rl | Frame::Lr => (y, -x),
            Frame::Up => (-y, x),
        }
    }

    /// Where it moves its text to, in a block whose lines have `room`, if it does.
    fn moved(&self, room: f32) -> Option<Moved> {
        let by = self.by(room);
        (by != (0.0, 0.0)).then(|| Moved {
            node: self.node,
            range: self.range.clone(),
            by,
        })
    }
}

/// The room that lines laid out as `params` says have.
pub(crate) fn room(params: &ParagraphParams) -> f32 {
    params.width.map_or(0.0, |w| w - 1e-3)
}

/// `p`, a paragraph whose lines have `room`, with what `moves` move where they do: one of its own.
pub(crate) fn place(p: Arc<Paragraph>, moves: &[Move], room: f32) -> Arc<Paragraph> {
    let moved: Vec<Moved> = moves.iter().filter_map(|m| m.moved(room)).collect();
    let mut p = Paragraph {
        id: paragraph_id(),
        ..Paragraph::clone(&p)
    };
    for g in &mut p.glyphs {
        let (x, y) = moved_at(&moved, g.cluster as usize);
        g.x += x;
        g.y += y;
    }
    Arc::new(p)
}

/// How far `moved` moves byte `at` of its text.
pub(crate) fn moved_at(moved: &[Moved], at: usize) -> (f32, f32) {
    let on = moved.iter().filter(|m| m.range.contains(&at));
    on.fold((0.0, 0.0), |(x, y), m| (x + m.by.0, y + m.by.1))
}

/// How far `moved` moves the box of span `k` of `spans`: by itself, and by those it's in.
pub(crate) fn moved_span(moved: &[Moved], spans: &[InlineSpan], k: usize) -> (f32, f32) {
    let range = &spans[k].range;
    let holds = |m: &&Moved| {
        m.range.start <= range.start
            && range.end <= m.range.end
            // One in it may have the same text.
            && spans[..=k].iter().any(|s| s.node == m.node)
    };
    let on = moved.iter().filter(holds);
    on.fold((0.0, 0.0), |(x, y), m| (x + m.by.0, y + m.by.1))
}

impl TextLayout {
    /// Whether any of it is drawn off its line, moved by an inline element's `position: relative`.
    #[inline]
    pub fn is_moved(&self) -> bool {
        !self.upright.moved().is_empty()
    }

    /// How far its text at byte `at` is moved off its line by the inline elements it's in, along the line and across it.
    /// Its glyphs are where that puts them; the lines are where they'd be without it.
    #[inline]
    pub fn moved(&self, at: usize) -> (f32, f32) {
        moved_at(self.upright.moved(), at)
    }

    /// How far the box of its `k`th inline element is moved: as its text is, but for what's in an element in it that's moved
    /// further.
    pub fn moved_span(&self, k: usize) -> (f32, f32) {
        moved_span(self.upright.moved(), &self.content.spans, k)
    }
}

impl Leaf {
    /// What a [`TextLayout`] has of it, laid out across the page in lines with `room`: which of its text is moved.
    pub(crate) fn uprights(&self, room: f32) -> Uprights {
        match &self.rare {
            None => Uprights::default(),
            Some(_) => Uprights::of(Vec::new(), self.moved(room)),
        }
    }

    /// Its inline elements' text that `position: relative` moves, laid out in lines with `room`.
    pub(crate) fn moved(&self, room: f32) -> Vec<Moved> {
        self.moves()
            .map_or(Vec::new(), |m| m.iter().filter_map(|m| m.moved(room)).collect())
    }

    /// Which way a move across its lines goes in the frame its boxes are laid out in. A vertical-lr paragraph's lines
    /// are turned around only once they're placed (see [`Paragraph::flip_lines`]), and moves are as they are then.
    pub(crate) fn down(&self) -> f32 {
        let flips = self
            .moves()
            .is_some_and(|m| m.first().is_some_and(|m| m.frame == Frame::Lr));
        if flips { -1.0 } else { 1.0 }
    }

    /// How far the inline elements that its `i`th float or positioned box is in move it, along its lines and down
    /// them, laid out with `room`.
    pub(crate) fn float_moved(&self, room: f32, i: usize) -> crate::flow::Point<f32> {
        let mut by = crate::flow::Point { x: 0.0, y: 0.0 };
        for m in self.moves().into_iter().flat_map(|m| m.iter()) {
            if m.floats.contains(&i) {
                let (x, y) = m.by(room);
                by.x += x;
                by.y += y * self.down();
            }
        }
        by
    }
}

impl Builder<'_> {
    /// Notes in `b` how far inline element `o`, which ends here, moves its text, if it does.
    pub(crate) fn note_move(&mut self, o: &Open, b: &mut InlineBuilder) {
        const SIDES: [Animatable; 4] = [Animatable::Top, Animatable::Right, Animatable::Bottom, Animatable::Left];
        let Some(style) = self.styles.get(o.node).filter(|s| s.position == Position::Relative) else {
            return;
        };
        let ctx = style.length_ctx(self.styles.root, (self.viewport.width, self.viewport.height));
        let samples = &self.styles.layout_samples;
        let insets = [0, 1, 2, 3].map(|i| {
            let own = LayoutValue::of_length_auto(style.inset[i], &ctx);
            let value = samples.get(o.node, SIDES[i]).unwrap_or(own);
            (value != LayoutValue::Size(Size::Auto)).then_some(value)
        });
        if style
            .inset
            .iter()
            .any(|i| matches!(i, LengthAuto::Length(l) if l.uses_viewport()))
        {
            self.built.uses_viewport(o.node);
        }
        if insets == [None; 4] {
            return;
        }
        b.moves.push(Move {
            node: o.node,
            range: b.spans[o.span].range.clone(),
            floats: o.floats..b.floats.len(),
            insets,
            ctx,
            frame: b.goes.0,
            rtl: b.goes.1,
        });
    }
}
