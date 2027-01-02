//! Stretches of a page's text, named by the document's own text nodes: found by what they say, and placed in what's
//! laid out, whose white space is collapsed and whose letters `text-transform` may have changed.

use std::borrow::Cow;
use std::ops::Range;

use crate::SetError;
use crate::dom::{NodeId, NodeKind, Tree};
use crate::hash::SlimMap;
use crate::layout::{EMPTY, LayoutResult, MAY_BREAK, Rect, TextLayout, is_control, is_unsaid};
use crate::style::Styles;
use crate::style::computed::{Display, UnicodeBidi, Visibility};
use crate::style::lists::Position as ListPosition;

use crate::document::{Document, Frame};

#[cfg(test)]
mod tests;

/// The character an inline box takes in the text it's in.
const OBJECT: char = '\u{fffc}';

/// Bytes `range` of what `t` says, without what's in it for its elements: the controls that `unicode-bidi` lays out around
/// their text, and what stands for those that are empty or lets a line break beside a box.
pub(crate) fn said<'a>(t: &'a TextLayout, styles: &Styles, range: Range<usize>) -> Cow<'a, str> {
    let text = &t.content.text[range.clone()];
    if !text.contains(is_unsaid) {
        return Cow::Borrowed(text);
    }
    let spans = &t.content.spans;
    let ordered = |n: NodeId| styles.get(n).is_some_and(|s| s.unicode_bidi != UnicodeBidi::Normal);
    let ordered = ordered(t.owner) || spans.iter().any(|s| ordered(s.node));
    // A letter like the one for an empty element may be the text's own: Persian is written with it.
    let empty = |at: usize| spans.iter().any(|s| s.range == (at..at + EMPTY.len_utf8()));
    let own = |(i, c): (usize, char)| {
        let unsaid = if c == EMPTY {
            empty(range.start + i)
        } else if c == MAY_BREAK {
            // One beside an inline box is there for it.
            let (before, after) = t.content.text.split_at(range.start + i);
            before.ends_with(OBJECT) || after[c.len_utf8()..].starts_with(OBJECT)
        } else {
            ordered && is_control(c)
        };
        (!unsaid).then_some(c)
    };
    Cow::Owned(text.char_indices().filter_map(own).collect())
}

/// A place in a document's text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextPosition {
    /// A text node, or an element, for all the text in it.
    pub node: NodeId,
    /// How far into its text, in UTF-8 bytes from the start: of a text node's own, or of all that's in an element, one
    /// text node's after another's.
    pub at: usize,
}

/// A stretch of a document's text, from one place to another after it, as a DOM `Range` is. It's of the text as the
/// document has it, before white space collapses or `text-transform` applies, and keeps its places in its nodes as
/// their text changes. One whose end comes before its start is of nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextRange {
    pub start: TextPosition,
    pub end: TextPosition,
}

impl TextRange {
    /// Bytes `range` of the text of `node`, a text node or an element: see [`TextPosition::at`].
    pub fn new(node: NodeId, range: Range<usize>) -> TextRange {
        TextRange {
            start: TextPosition { node, at: range.start },
            end: TextPosition { node, at: range.end },
        }
    }
}

/// A stretch of a text node and where it's laid out: byte for byte when both are as long, or else one character
/// drawn as others.
#[derive(Clone, Debug, PartialEq)]
struct Piece {
    node: NodeId,
    from: Range<usize>,
    /// The layout's text it's in, and where.
    text: usize,
    to: Range<usize>,
}

impl Piece {
    fn exact(&self) -> bool {
        self.from.len() == self.to.len()
    }
}

/// Where the text nodes flowing in one box are in its laid-out texts.
#[derive(Debug, Default)]
struct Flow {
    /// In order of both the document and the layout.
    pieces: Vec<Piece>,
    /// Each text node's.
    of: SlimMap<NodeId, Range<usize>>,
}

impl Flow {
    /// Matches the text nodes in box `owner` to `texts`, its laid-out texts, in order.
    fn new(tree: &Tree, layout: &LayoutResult, styles: &Styles, owner: NodeId, texts: &[u32]) -> Flow {
        let mut flow = Flow::default();
        let mut at = Cursor {
            layout,
            texts,
            k: 0,
            at: 0,
        };
        let mut stack: Vec<NodeId> = tree.rendered(owner).collect();
        stack.reverse();
        while let Some(n) = stack.pop() {
            match &tree.node(n).kind {
                NodeKind::Text(t) => {
                    // What's in a `::first-letter` box is the start of the text after it.
                    let from = tree.letter_len(n);
                    let letter = tree.node(n).parent().and_then(|p| tree.first_letter(p));
                    let n = letter.map_or(n, |l| l.text);
                    let first = flow.pieces.len();
                    at.text(n, &t[from..], from, &mut flow.pieces);
                    let end = flow.pieces.len();
                    flow.of.entry(n).or_insert(first..end).end = end;
                }
                // What has a box of its own has its own texts, as a marker beside its list item does.
                NodeKind::Element(_) => {
                    let shown = styles
                        .get(n)
                        .is_some_and(|s| s.display != Display::None && s.marker != Some(ListPosition::Outside));
                    if shown && layout.box_of(n).is_none() {
                        let from = stack.len();
                        stack.extend(tree.rendered(n));
                        stack[from..].reverse();
                    }
                }
                NodeKind::Document => {}
            }
        }
        flow
    }

    /// Where byte `at` of text node `node` starts something: the text and the byte, or the next laid out after it.
    fn start(&self, node: NodeId, at: usize) -> Option<(usize, usize)> {
        let own = self.of.get(&node)?;
        let mut i = own.start;
        while i < own.end && self.pieces[i].from.end <= at {
            i += 1;
        }
        let Some(p) = self.pieces.get(i) else {
            return self.pieces.last().map(|p| (p.text, p.to.end));
        };
        let into = if i < own.end && p.exact() {
            at.saturating_sub(p.from.start)
        } else {
            0
        };
        Some((p.text, p.to.start + into))
    }

    /// Where byte `at` of text node `node` ends something: the text and the byte, or the end of the last laid out
    /// before it.
    fn end(&self, node: NodeId, at: usize) -> Option<(usize, usize)> {
        let own = self.of.get(&node)?;
        let mut i = own.end;
        while i > own.start && self.pieces[i - 1].from.start >= at {
            i -= 1;
        }
        let p = &self.pieces[i.checked_sub(1)?];
        let to = if i > own.start && p.exact() {
            p.to.start + (at - p.from.start).min(p.to.len())
        } else {
            p.to.end
        };
        Some((p.text, to))
    }

    /// The document's places that bytes `range` of laid-out text `text` come from; `None` when nothing in the
    /// document does.
    fn source(&self, text: usize, range: Range<usize>) -> Option<TextRange> {
        let within = |p: &&Piece| p.text == text && p.to.start < range.end && p.to.end > range.start;
        let (a, b) = (self.pieces.iter().find(within)?, self.pieces.iter().rfind(within)?);
        Some(TextRange {
            start: TextPosition {
                node: a.node,
                at: a.from.start
                    + if a.exact() {
                        range.start.saturating_sub(a.to.start)
                    } else {
                        0
                    },
            },
            end: TextPosition {
                node: b.node,
                at: if b.exact() {
                    b.from.start + (range.end - b.to.start).min(b.from.len())
                } else {
                    b.from.end
                },
            },
        })
    }
}

/// Where matching text nodes to laid-out texts has come to.
struct Cursor<'a> {
    layout: &'a LayoutResult,
    texts: &'a [u32],
    k: usize,
    at: usize,
}

impl Cursor<'_> {
    /// What's laid out from here on, of the text this is in.
    fn rest(&self) -> Option<&str> {
        self.layout.texts[*self.texts.get(self.k)? as usize]
            .content
            .text
            .get(self.at..)
    }

    /// Matches `t`, text node `node`'s text from byte `skipped` on, adding what's laid out of it to `pieces`.
    fn text(&mut self, node: NodeId, t: &str, skipped: usize, pieces: &mut Vec<Piece>) {
        let first = pieces.len();
        for (from, c) in t.char_indices().map(|(i, c)| (skipped + i, c)) {
            let space = c.is_whitespace();
            let len = loop {
                let Some(rest) = self.rest() else { return };
                match rest.chars().next() {
                    // White space at the end of a line of text isn't laid out; a letter starts the next text.
                    None if space => break 0,
                    None => {
                        self.k += 1;
                        self.at = 0;
                    }
                    Some(OBJECT) if c != OBJECT => self.at += OBJECT.len_utf8(),
                    // One `unicode-bidi` put there, or that stands for an empty element or beside a box.
                    Some(l) if is_unsaid(l) && c != l => self.at += l.len_utf8(),
                    Some(l) if space => break if l.is_whitespace() { l.len_utf8() } else { 0 },
                    // A line break's, or a space the document doesn't have.
                    Some(l) if l.is_whitespace() => self.at += l.len_utf8(),
                    Some(l) => break drawn(c, l, rest),
                }
            };
            if len == 0 {
                continue;
            }
            let (from, to) = (from..from + c.len_utf8(), self.at..self.at + len);
            self.at = to.end;
            let text = self.texts[self.k] as usize;
            match pieces[first..].last_mut() {
                Some(p)
                    if p.exact()
                        && from.len() == len
                        && (p.text, p.from.end, p.to.end) == (text, from.start, to.start) =>
                {
                    p.from.end = from.end;
                    p.to.end = to.end;
                }
                _ => pieces.push(Piece { node, from, text, to }),
            }
        }
    }
}

/// How many bytes of `rest`, which starts with `l`, letter `c` is drawn as: itself, itself in the other case (which
/// may be several letters), or one that stands for it.
fn drawn(c: char, l: char, rest: &str) -> usize {
    if c == l {
        return c.len_utf8();
    }
    let cased = |case: &mut dyn Iterator<Item = char>| {
        let s: String = case.collect();
        (rest.starts_with(&s)).then_some(s.len())
    };
    cased(&mut c.to_uppercase())
        .or_else(|| cased(&mut c.to_lowercase()))
        .unwrap_or(l.len_utf8())
}

/// The text node place `p` is in, and the byte there. The `end` of a stretch in an element is where a text node ends
/// rather than where the next starts.
fn text_node(tree: &Tree, p: TextPosition, end: bool) -> Option<(NodeId, usize)> {
    tree.get(p.node)?;
    let (mut found, mut at) = (None, p.at);
    for n in tree.descendants(p.node) {
        let Some(t) = tree.node(n).text() else { continue };
        found = Some((n, at.min(t.len())));
        if at < t.len() || end && at == t.len() {
            break;
        }
        at -= t.len().min(at);
    }
    found
}

/// The text node after `node` in the document, or the one before it.
fn beside(tree: &Tree, node: NodeId, after: bool) -> Option<NodeId> {
    let sibling = |n: NodeId| match after {
        true => tree.node(n).next_sibling(),
        false => tree.node(n).prev_sibling(),
    };
    let child = |n: NodeId| match after {
        true => tree.node(n).first_child(),
        false => tree.node(n).last_child(),
    };
    let mut at = node;
    loop {
        // Out to what has something on that side, and into it.
        let next = loop {
            match sibling(at) {
                Some(next) => break next,
                None => at = tree.node(at).parent()?,
            }
        };
        at = next;
        while let Some(inner) = child(at) {
            at = inner;
        }
        if tree.node(at).text().is_some() {
            return Some(at);
        }
    }
}

/// Whether `node` is in a generated box, but for one that has the element's own text: a `::first-letter`, or what
/// stands for the element in a `::first-line`.
fn made(tree: &Tree, node: NodeId) -> bool {
    let node = tree.out_of_line(node);
    tree.first_letter(node).is_none() && tree.outside_generated(node) != node
}

/// Places [`TextRange`]s in a layout, keeping what it worked out of each box's text for the next.
pub(crate) struct Placer<'a> {
    tree: &'a Tree,
    layout: &'a LayoutResult,
    styles: &'a Styles,
    /// Each box's laid-out texts.
    texts: SlimMap<NodeId, Vec<u32>>,
    flows: SlimMap<NodeId, Flow>,
}

impl<'a> Placer<'a> {
    pub(crate) fn new(tree: &'a Tree, layout: &'a LayoutResult, styles: &'a Styles) -> Placer<'a> {
        let mut texts: SlimMap<NodeId, Vec<u32>> = SlimMap::default();
        for (i, t) in layout.texts.iter().enumerate() {
            texts.entry(t.owner).or_default().push(i as u32);
        }
        Placer {
            tree,
            layout,
            styles,
            texts,
            flows: SlimMap::default(),
        }
    }

    fn flow(&mut self, owner: NodeId) -> &Flow {
        let (tree, layout, styles) = (self.tree, self.layout, self.styles);
        let texts = self.texts.get(&owner).map_or(&[][..], |t| t);
        self.flows
            .entry(owner)
            .or_insert_with(|| Flow::new(tree, layout, styles, owner, texts))
    }

    /// Where byte `at` of text node `node` starts something, or ends it: the laid-out text and the byte in that.
    fn placed(&mut self, node: NodeId, at: usize, end: bool) -> Option<(usize, usize)> {
        let text = self.tree.node(node).text()?;
        let mut at = at.min(text.len());
        while !text.is_char_boundary(at) {
            at -= 1;
        }
        // The start of the text may be in a box of its own, a floated `::first-letter`.
        let letter = self.tree.letter_of(node);
        let letter = letter.filter(|(_, l)| at < l.len || end && at == l.len);
        let boxed = |n: &NodeId| self.layout.box_of(*n).is_some();
        let owner = letter
            .map(|(n, _)| n)
            .filter(boxed)
            .or_else(|| self.tree.ancestors(node).find(boxed))?;
        let flow = self.flow(owner);
        if end { flow.end(node, at) } else { flow.start(node, at) }
    }

    /// Where `r` starts and ends: the laid-out texts and the bytes in them. White space between blocks and what's in
    /// `display: none` aren't laid out, so an end in one is the nearest place in the range that is.
    fn ends(&mut self, r: &TextRange) -> Option<[(usize, usize); 2]> {
        let (first, from) = text_node(self.tree, r.start, false)?;
        let (last, to) = text_node(self.tree, r.end, true)?;
        let (mut node, mut at) = (first, from);
        let start = loop {
            if let Some(p) = self.placed(node, at, false) {
                break p;
            }
            if node == last {
                return None;
            }
            (node, at) = (beside(self.tree, node, true)?, 0);
        };
        let (mut node, mut at) = (last, to);
        let end = loop {
            if let Some(p) = self.placed(node, at, true) {
                break p;
            }
            if node == first {
                return None;
            }
            (node, at) = (beside(self.tree, node, false)?, usize::MAX);
        };
        Some([start, end])
    }

    /// The bytes of each laid-out text that `r` covers, in order: none when nothing of it is laid out. A text is there
    /// more than once when it has what generated boxes say (`::before`, a list item's marker) in it, which is left out.
    pub(crate) fn place(&mut self, r: &TextRange) -> Vec<(usize, Range<usize>)> {
        let Some([(i, from), (j, to)]) = self.ends(r) else {
            return Vec::new();
        };
        if i > j {
            return Vec::new();
        }
        let (tree, layout) = (self.tree, self.layout);
        let mut out: Vec<(usize, Range<usize>)> = Vec::new();
        for (k, t) in layout.texts.iter().enumerate().take(j + 1).skip(i) {
            let runs = &t.content.runs;
            let start = if k == i { from } else { 0 };
            let end = if k == j { to } else { t.content.text.len() };
            let first = runs.partition_point(|run| run.range.end <= start);
            for run in runs[first..].iter().take_while(|run| run.range.start < end) {
                let r = run.range.start.max(start)..run.range.end.min(end);
                let own = t.node_of(run.style).is_some_and(|n| !made(tree, n));
                if !own || r.is_empty() {
                    continue;
                }
                match out.last_mut() {
                    Some((text, last)) if *text == k && last.end == r.start => last.end = r.end,
                    _ => out.push((k, r)),
                }
            }
        }
        out
    }

    /// The document's places that bytes `range` of laid-out text `text` come from, when it's the document's own
    /// text rather than generated.
    fn source(&mut self, text: usize, range: Range<usize>) -> Option<TextRange> {
        let owner = self.layout.texts[text].owner;
        let r = self.flow(owner).source(text, range)?;
        let own = |n| !made(self.tree, n);
        (own(r.start.node) && own(r.end.node)).then_some(r)
    }
}

/// Which ends of a match have to be at a word's edge.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Edges {
    pub(crate) start: bool,
    pub(crate) end: bool,
}

/// Whether `c` is of a script written without spaces between words: Thai, Lao, Burmese, Khmer, kana or Han.
fn unspaced(c: char) -> bool {
    matches!(c, '\u{e00}'..='\u{eff}' | '\u{1000}'..='\u{109f}' | '\u{1780}'..='\u{17ff}'
        | '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{f900}'..='\u{faff}'
        | '\u{20000}'..='\u{3ffff}')
}

/// Text to look in: its letters folded to one case and each run of white space one space, with the byte each came
/// from.
#[derive(Debug, Default)]
pub(crate) struct Folded {
    chars: Vec<char>,
    at: Vec<usize>,
}

impl Folded {
    pub(crate) fn new(text: &str) -> Folded {
        let mut f = Folded {
            chars: Vec::new(),
            at: Vec::new(),
        };
        for (i, c) in text.char_indices() {
            if c.is_whitespace() {
                if f.chars.last() != Some(&' ') {
                    f.chars.push(' ');
                    f.at.push(i);
                }
                continue;
            }
            // What isn't drawn (a soft hyphen, and what stands for one that doesn't break) isn't looked for.
            if matches!(c, '\u{ad}' | '\u{34f}' | '\u{200b}') || is_unsaid(c) {
                continue;
            }
            for l in c.to_lowercase() {
                f.chars.push(l);
                f.at.push(i);
            }
        }
        f.at.push(text.len());
        f
    }

    /// Whether character `i` starts a word, or anything but goes on with one: as one goes on through letters and
    /// digits, but in writing that has no spaces between its words, whose every letter may start one.
    fn edge(&self, i: usize) -> bool {
        let word = |i: usize| self.chars.get(i).is_some_and(|&c| c.is_alphanumeric() && !unspaced(c));
        i == 0 || !(word(i - 1) && word(i))
    }

    /// Whether `range` starts and ends where `edges` asks.
    pub(crate) fn within(&self, range: &Range<usize>, edges: Edges) -> bool {
        (!edges.start || self.edge(range.start)) && (!edges.end || self.edge(range.end))
    }

    /// Every place `query` is, in order, those that overlap too. No letter of the text is read again for a place that
    /// turned out not to be one, however long the query is ([Knuth, Morris and
    /// Pratt](https://en.wikipedia.org/wiki/Knuth%E2%80%93Morris%E2%80%93Pratt_algorithm)).
    pub(crate) fn places<'a>(&'a self, query: &'a Query) -> impl Iterator<Item = Range<usize>> + 'a {
        let (find, starts) = (&query.text.chars[..], &query.starts[..]);
        let mut same = 0;
        let mut chars = self.chars.iter().enumerate();
        std::iter::from_fn(move || {
            if find.is_empty() || find.len() > self.chars.len() {
                return None;
            }
            for (i, c) in chars.by_ref() {
                same = goes_on(find, starts, same, *c);
                if same == find.len() {
                    same = starts[same - 1];
                    return Some(i + 1 - find.len()..i + 1);
                }
            }
            None
        })
    }

    /// Where `query` is, in order and not overlapping.
    fn matches<'a>(&'a self, query: &'a Query) -> impl Iterator<Item = Range<usize>> + 'a {
        let mut from = 0;
        self.places(query).filter(move |m| {
            let apart = m.start >= from;
            if apart {
                from = m.end;
            }
            apart
        })
    }

    /// The first character from `from` on that isn't white space.
    pub(crate) fn word(&self, from: usize) -> Option<usize> {
        (from..self.chars.len()).find(|&i| self.chars[i] != ' ')
    }

    /// The bytes characters `range` came from.
    pub(crate) fn bytes(&self, range: &Range<usize>) -> Range<usize> {
        self.at[range.start]..self.at[range.end]
    }
}

/// What to look for in a [`Folded`] text.
#[derive(Debug, Default)]
pub(crate) struct Query {
    text: Folded,
    /// For each of its characters, how many of those up to it are also what it starts with, short of them all: how much
    /// of it is found still when the next character isn't the one it wants.
    starts: Vec<usize>,
}

impl Query {
    /// `text` without the white space around it.
    pub(crate) fn new(text: &str) -> Query {
        let text = Folded::new(text.trim());
        let mut starts = Vec::with_capacity(text.chars.len());
        for (i, &c) in text.chars.iter().enumerate() {
            let same = match i {
                0 => 0,
                _ => goes_on(&text.chars, &starts, starts[i - 1], c),
            };
            starts.push(same);
        }
        Query { text, starts }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.text.chars.is_empty()
    }
}

#[cfg(test)]
thread_local! {
    /// How many letters were compared on this thread.
    pub(crate) static COMPARED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many characters of `find` are found with `c`, after `same` of them were.
fn goes_on(find: &[char], starts: &[usize], mut same: usize, c: char) -> usize {
    loop {
        #[cfg(test)]
        COMPARED.set(COMPARED.get() + 1);
        if find[same] == c {
            return same + 1;
        }
        if same == 0 {
            return 0;
        }
        same = starts[same - 1];
    }
}

/// A text to look in: one laid out, with the floated `::first-letter` before it that starts it.
pub(crate) struct Block {
    pub(crate) folded: Folded,
    text: usize,
    /// The letter's text, and how many bytes it has.
    letter: Option<(usize, usize)>,
}

impl Block {
    /// The document's places that characters `range` come from.
    pub(crate) fn source(&self, placer: &mut Placer<'_>, range: &Range<usize>) -> Option<TextRange> {
        let r = self.folded.bytes(range);
        let Some((letter, len)) = self.letter.filter(|l| r.start < l.1) else {
            let before = self.letter.map_or(0, |l| l.1);
            return placer.source(self.text, r.start - before..r.end - before);
        };
        let first = placer.source(letter, r.start..r.end.min(len))?;
        if r.end <= len {
            return Some(first);
        }
        let rest = placer.source(self.text, 0..r.end - len)?;
        Some(TextRange {
            start: first.start,
            end: rest.end,
        })
    }
}

/// Whether the user can see any of text `t`.
fn visible(styles: &Styles, t: &TextLayout) -> bool {
    t.nodes()
        .any(|n| styles.get(n).is_some_and(|s| s.visibility == Visibility::Visible))
}

impl Document {
    /// Where `text` is on the page as last laid out, in order, for [`Document::set_highlight`] to show: in any case, its
    /// white space matching any, across inline elements but not from one block to the next. Text that isn't laid
    /// out (`display: none`, or left out by `content-visibility` at the time), is hidden or is generated isn't found.
    pub fn find_text(&self, text: &str) -> Vec<TextRange> {
        let query = Query::new(text);
        let Some((frame, _)) = self.current.as_ref() else {
            return Vec::new();
        };
        let mut placer = Placer::new(&self.tree, &frame.layout, &frame.styles);
        let mut out = Vec::new();
        for b in self.text_blocks(frame) {
            for m in b.folded.matches(&query) {
                out.extend(b.source(&mut placer, &m));
            }
        }
        out
    }

    /// The text node place `p` is in.
    pub(crate) fn text_node_at(&self, p: TextPosition) -> Option<NodeId> {
        text_node(&self.tree, p, false).map(|(node, _)| node)
    }

    /// The texts of `frame` the user can see, in order.
    pub(crate) fn text_blocks(&self, frame: &Frame) -> Vec<Block> {
        let mut letter: Option<(usize, &str)> = None;
        let mut out = Vec::new();
        for (i, t) in frame.layout.texts.iter().enumerate() {
            if !visible(&frame.styles, t) {
                continue;
            }
            let text = &*t.content.text;
            if self.starts_next(t.owner) {
                letter = Some((i, text));
                continue;
            }
            let letter = letter.take();
            out.push(Block {
                folded: match letter {
                    Some((_, l)) => Folded::new(&format!("{l}{text}")),
                    None => Folded::new(text),
                },
                text: i,
                letter: letter.map(|(i, l)| (i, l.len())),
            });
        }
        out
    }

    /// Whether the text in box `owner` goes on in the next text laid out: it's a floated `::first-letter`.
    pub(crate) fn starts_next(&self, owner: NodeId) -> bool {
        self.tree.first_letter(owner).is_some()
    }

    /// Whether `range` can be of the page's text: [`SetError::Gone`] when what it's in isn't in the document anymore,
    /// and [`SetError::Invalid`] when either end is past the end of the text or inside a character.
    pub(crate) fn check_text(&self, range: &TextRange) -> Result<(), SetError> {
        [range.start, range.end].iter().try_for_each(|p| {
            if self.tree.get(p.node).is_none() {
                return Err(SetError::Gone);
            }
            let mut at = p.at;
            for n in self.tree.descendants(p.node) {
                let Some(t) = self.tree.node(n).text() else { continue };
                if at <= t.len() {
                    return t.is_char_boundary(at).then_some(()).ok_or(SetError::Invalid);
                }
                at -= t.len();
            }
            if at == 0 { Ok(()) } else { Err(SetError::Invalid) }
        })
    }

    /// Where `range` is on the page: a rectangle for each line it's on, scrolled where its scroll containers are, as
    /// [`Document::element_rect`] has boxes. None when it isn't laid out.
    pub fn text_rects(&self, range: &TextRange) -> Vec<Rect> {
        let Some((frame, _)) = self.current.as_ref() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (i, r) in self.text_places(range) {
            let t = &frame.layout.texts[i];
            let at = self.text_rect(t);
            out.push(Rect::new(r.x + at.x - t.rect.x, r.y + at.y - t.rect.y, r.w, r.h));
        }
        out
    }

    /// The texts `range` is in and where in each of them, a rectangle for each line, as laid out: before scrolling and
    /// transforms.
    pub(crate) fn text_places(&self, range: &TextRange) -> Vec<(usize, Rect)> {
        let Some((frame, _)) = self.current.as_ref() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (i, r) in Placer::new(&self.tree, &frame.layout, &frame.styles).place(range) {
            let t = &frame.layout.texts[i];
            let lines = &t.paragraph.lines;
            let first = lines.partition_point(|l| l.range.end <= r.start);
            for line in lines[first..].iter().take_while(|l| l.range.start < r.end) {
                let shift = t.shift(line);
                let (mut x0, mut x1) = (f32::INFINITY, f32::NEG_INFINITY);
                // As tall as it takes for what `position: relative` moves off its line.
                let (mut up, mut down) = (f32::INFINITY, f32::NEG_INFINITY);
                for g in &t.paragraph.glyphs[line.glyphs.clone()] {
                    if r.contains(&(g.cluster as usize)) {
                        let (_, dy) = t.moved(g.cluster as usize);
                        (up, down) = (up.min(dy), down.max(dy));
                        x0 = x0.min(g.x + shift);
                        x1 = x1.max(g.x + shift + g.advance);
                    }
                }
                if x0 < x1 {
                    let r = t.rect_to_page(Rect::new(x0, line.top + up, x1 - x0, line.height + down - up));
                    out.push((i, Rect::new(t.rect.x + r.x, t.rect.y + r.y, r.w, r.h)));
                }
            }
        }
        out
    }

    /// The text of `range` as the page shows it: its white space collapsed, each block's on a line of its own.
    pub fn range_text(&self, range: &TextRange) -> String {
        let Some((frame, _)) = self.current.as_ref() else {
            return String::new();
        };
        let mut out = String::new();
        let mut last = None;
        let mut goes_on = true;
        for (i, r) in Placer::new(&self.tree, &frame.layout, &frame.styles).place(range) {
            let t = &frame.layout.texts[i];
            if !goes_on && last != Some(i) {
                out.push('\n');
            }
            last = Some(i);
            goes_on = self.starts_next(t.owner);
            out.push_str(&said(t, &frame.styles, r));
        }
        out
    }
}
