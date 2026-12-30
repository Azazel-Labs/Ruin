//! Where a text area's characters are on its lines, from its text box's laid out paragraph: a caret's place,
//! the character a point lands on, and the lines' starts and ends. A text ending in a line break has one more,
//! empty line under its last, where a caret after the break goes.

use std::ops::Range;

use ruin_css::grapheme;

use crate::document::Frame;
use crate::document::letters::{self, Letter};
use crate::dom::NodeId;
use crate::layout::TextLayout;
use crate::style::computed::{TextAlign, TextDirection};

/// Where a caret goes on an empty line of text box `inner`, in pixels from the box's padding edge: at the side the
/// text is aligned to, where the first character typed will be.
pub(super) fn empty_left(frame: &Frame, inner: NodeId) -> f32 {
    let (Some(b), Some(s)) = (frame.layout.box_of(inner), frame.styles.get(inner)) else {
        return 0.0;
    };
    let rtl = s.direction == TextDirection::Rtl;
    let part = match s.text_align {
        TextAlign::Left | TextAlign::LegacyLeft => 0.0,
        TextAlign::Center | TextAlign::LegacyCenter => 0.5,
        TextAlign::Right | TextAlign::LegacyRight => 1.0,
        TextAlign::Start | TextAlign::Justify => f32::from(u8::from(rtl)),
        TextAlign::End => f32::from(u8::from(!rtl)),
    };
    let content = b.content_box();
    content.x - b.padding_box().x + content.w * part
}

/// One line of a text box: where its bytes start, and its top, height and left (where a caret at its start
/// goes), in pixels from the box's padding edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Row {
    pub start: usize,
    pub top: f32,
    pub height: f32,
    pub left: f32,
}

/// A text box's lines, with the empty one after a final line break.
pub(super) struct Rows<'a> {
    /// The paragraph, when the box has text.
    text: Option<&'a TextLayout>,
    /// The text laid out (empty without a paragraph).
    shown: &'a str,
    /// The box's padding edge, in page pixels.
    origin: (f32, f32),
    /// Whether the text ends in a line break the paragraph has no line after.
    trailing: bool,
    /// How tall an empty box's line is.
    empty_height: f32,
    /// Where a caret goes on an empty line.
    empty_left: f32,
    /// Whether the box's direction is right to left, which its empty lines go by.
    rtl: bool,
}

impl<'a> Rows<'a> {
    pub fn of(frame: &'a Frame, inner: NodeId) -> Option<Self> {
        let layout = &frame.layout;
        let b = layout.box_of(inner)?;
        let pad = b.padding_box();
        let text = layout
            .texts
            .iter()
            .find(|t| t.owner == inner)
            .filter(|t| !t.paragraph.lines.is_empty());
        let shown: &str = text.map_or("", |t| &t.content.text);
        let trailing = shown.ends_with('\n')
            && text.is_some_and(|t| t.paragraph.lines.last().is_some_and(|l| l.range.start < shown.len()));
        Some(Rows {
            text,
            shown,
            origin: (pad.x, pad.y),
            trailing,
            empty_height: b.content_box().h,
            empty_left: empty_left(frame, inner),
            rtl: frame
                .styles
                .get(inner)
                .is_some_and(|s| s.direction == TextDirection::Rtl),
        })
    }

    /// The text on the lines: what the field shows, a placeholder too.
    pub fn shown(&self) -> &'a str {
        self.shown
    }

    /// How many lines there are; one, empty, without text.
    pub fn count(&self) -> usize {
        self.text
            .map_or(1, |t| t.paragraph.lines.len() + usize::from(self.trailing))
    }

    pub fn get(&self, i: usize) -> Row {
        let Some(t) = self.text else {
            return Row {
                start: 0,
                top: 0.0,
                height: self.empty_height,
                left: self.empty_left,
            };
        };
        let lines = &t.paragraph.lines;
        let (dx, dy) = (t.rect.x - self.origin.0, t.rect.y - self.origin.1);
        let (l, below) = match lines.get(i) {
            Some(l) => (l, false),
            None => (&lines[lines.len() - 1], true),
        };
        Row {
            start: if below { self.shown.len() } else { l.range.start },
            top: dy + l.top + if below { l.height } else { 0.0 },
            height: l.height,
            left: if below { self.empty_left } else { dx + t.shift(l) + l.x },
        }
    }

    /// The line byte `at` is on: the last that starts at or before it.
    pub fn row_of(&self, at: usize) -> usize {
        (1..self.count())
            .take_while(|&i| self.get(i).start <= at)
            .last()
            .unwrap_or(0)
    }

    /// The line `y` pixels down from the box's padding edge is on: the first whose bottom is below it, or the
    /// last.
    pub fn row_at(&self, y: f32) -> usize {
        let n = self.count();
        (0..n)
            .find(|&i| {
                let r = self.get(i);
                y < r.top + r.height
            })
            .unwrap_or(n - 1)
    }

    /// Where a caret at byte `at` is drawn: its x, and its line's top and height.
    pub fn caret(&self, at: usize) -> (f32, f32, f32) {
        let i = self.row_of(at);
        let row = self.get(i);
        let letters = self.letters(i);
        let x = letters::caret(&letters, at, self.row_end(i)).unwrap_or(row.left);
        // A caret is drawn to the right of where it is, which at the start of a line read from the right is outside.
        let x = if self.rtl(i) {
            x.min((extent(&letters, row.left)[1] - 1.0).max(0.0))
        } else {
            x
        };
        (x, row.top, row.height)
    }

    /// The left and right of what's drawn on line `i`, and how far from its left each of the bytes `at`, in order, is.
    /// None are in text that's read from the right, or both ways: they're in no such order.
    pub fn places(&self, i: usize, at: impl Iterator<Item = usize>) -> ([f32; 2], Vec<f32>) {
        let mut letters = self.letters(i);
        let end = self.row_end(i);
        letters.retain(|l| l.range.start < end);
        let [left, right] = extent(&letters, self.get(i).left);
        if letters.iter().any(|l| l.rtl) {
            return ([left, right], Vec::new());
        }
        let mut after = letters.iter().peekable();
        let places = at
            .map(|at| {
                while after.next_if(|l| l.range.start < at).is_some() {}
                after.peek().map_or(right, |l| l.left) - left
            })
            .collect();
        ([left, right], places)
    }

    /// The byte of line `i` nearest `x` pixels from the box's padding edge: at a character's start, or the
    /// line's end.
    pub fn byte_in_row(&self, i: usize, x: f32) -> usize {
        let end = self.row_end(i);
        letters::nearest(&self.letters(i), x)
            .filter(|&c| c < end)
            .unwrap_or_else(|| end.max(self.get(i).start))
    }

    /// Whether line `i` is read from right to left: an empty one goes by the box's direction.
    pub fn rtl(&self, i: usize) -> bool {
        self.text
            .and_then(|t| t.paragraph.lines.get(i))
            .filter(|l| !l.range.is_empty())
            .map_or(self.rtl, |l| l.rtl)
    }

    /// The left and right of what's on line `i`.
    pub fn extent(&self, i: usize) -> [f32; 2] {
        extent(&self.letters(i), self.get(i).left)
    }

    /// Where the characters of line `i` in `range` are, from the left: one piece, or more in text of both directions.
    pub fn pieces(&self, i: usize, range: Range<usize>) -> Vec<[f32; 2]> {
        letters::pieces(&self.letters(i), range)
    }

    /// Where a selection of `range` is drawn in a box `width` wide: one line's characters, or the first line's to its
    /// end, the whole lines between, and the last line's from its start.
    pub fn selected(&self, range: Range<usize>, width: f32) -> [Option<Stretch>; 3] {
        let (a, b) = (self.row_of(range.start), self.row_of(range.end));
        let (first, last) = (self.get(a), self.get(b));
        let stretch = |mut pieces: Vec<[f32; 2]>, row: Row| {
            for p in &mut pieces {
                *p = p.map(|x| x.clamp(0.0, width));
            }
            let pieces = letters::joined(pieces);
            (!pieces.is_empty()).then_some(Stretch {
                pieces,
                top: row.top,
                height: row.height,
            })
        };
        if a == b {
            let pieces = self.pieces(a, range);
            let one = (!pieces.is_empty()).then_some(Stretch {
                pieces,
                top: first.top,
                height: first.height,
            });
            return [one, None, None];
        }
        // Beside a line's characters: after its end, or before its start.
        let beside = |i: usize, end: bool| {
            let [left, right] = self.extent(i);
            if self.rtl(i) == end {
                [0.0, left]
            } else {
                [right, width]
            }
        };
        let mut from = self.pieces(a, range.start..usize::MAX);
        from.push(beside(a, true));
        let mut to = self.pieces(b, last.start..range.end);
        to.push(beside(b, false));
        let top = first.top + first.height;
        let between = (last.top - top > 0.5).then(|| Stretch {
            pieces: vec![[0.0, width]],
            top,
            height: last.top - top,
        });
        [stretch(from, first), between, stretch(to, last)]
    }

    /// Where line `i` ends: before the line break or the space it wrapped at, or at the text's end on the last.
    pub fn row_end(&self, i: usize) -> usize {
        if i + 1 >= self.count() {
            return self.shown.len();
        }
        let (start, next) = (self.get(i).start, self.get(i + 1).start);
        grapheme::prev(self.shown, next).max(start)
    }

    /// Line `i`'s characters, in pixels from the box's padding edge; none on the empty line after a final break.
    fn letters(&self, i: usize) -> Vec<Letter> {
        let Some((t, l)) = self.text.and_then(|t| Some((t, t.paragraph.lines.get(i)?))) else {
            return Vec::new();
        };
        let shift = t.rect.x + t.shift(l) - self.origin.0;
        let mut letters = letters::letters(&t.paragraph, l, self.shown);
        for l in &mut letters {
            (l.left, l.right) = (l.left + shift, l.right + shift);
        }
        letters
    }
}

/// The left and right of `letters`, or `empty` without any.
fn extent(letters: &[Letter], empty: f32) -> [f32; 2] {
    match (letters.first(), letters.last()) {
        (Some(a), Some(b)) => [a.left, b.right],
        _ => [empty; 2],
    }
}

/// Part of a selection, or an underline: pieces of a line, from the left (one, but in text of both directions), and
/// its top and height.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Stretch {
    pub pieces: Vec<[f32; 2]>,
    pub top: f32,
    pub height: f32,
}

/// How wide a box over `pieces` is, as CSS, showing only them: it's clipped to them when there are several.
pub(super) fn over(pieces: &[[f32; 2]]) -> (f32, String) {
    use std::fmt::Write;
    let (Some(first), Some(last)) = (pieces.first(), pieces.last()) else {
        return (0.0, "width: 0px".into());
    };
    let x = first[0];
    let mut style = format!("width: {}px", last[1] - x);
    if pieces.len() > 1 {
        // One shape, back along the top between the pieces.
        style += "; clip-path: polygon(";
        for (i, p) in pieces.iter().enumerate() {
            let [a, b] = p.map(|p| p - x);
            let comma = if i == 0 { "" } else { ", " };
            let _ = write!(style, "{comma}{a}px 0px, {b}px 0px, {b}px 100%, {a}px 100%, {a}px 0px");
        }
        style += ")";
    }
    (x, style)
}
