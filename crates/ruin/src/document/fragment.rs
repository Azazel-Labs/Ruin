//! Following a link into a page: to the element its fragment names, or the text it quotes
//! (`#:~:text=start,end`, as [Scroll to Text Fragment](https://wicg.github.io/scroll-to-text-fragment/) has it).

use std::ops::Range;

use crate::dom::NodeId;
use crate::layout::Rect;

use crate::document::text_range::{Edges, Folded, Placer, TextRange, visible};
use crate::document::{Document, TextMark};

#[cfg(test)]
mod tests;

/// What starts a fragment's part for the browser rather than the page.
const DIRECTIVE: &str = ":~:";

/// One `text=` of a fragment: `[prefix-,]start[,end][,-suffix]`.
#[derive(Debug, Default)]
struct Quote {
    /// What comes right before the text and right after it: neither is marked.
    prefix: Option<Folded>,
    suffix: Option<Folded>,
    start: Folded,
    /// What the text ends with, when it's quoted by its ends alone.
    end: Option<Folded>,
}

impl Quote {
    /// Reads what's after `text=`; `None` when it isn't one.
    fn parse(value: &str) -> Option<Quote> {
        let mut parts: Vec<&str> = value.split(',').collect();
        let folded = |s: &str| Some(Folded::query(&percent_decoded(s))).filter(|f| !f.is_empty());
        let mut quote = Quote::default();
        if parts.len() > 1
            && let Some(p) = parts[0].strip_suffix('-')
        {
            quote.prefix = Some(folded(p)?);
            parts.remove(0);
        }
        if parts.len() > 1
            && let Some(s) = parts[parts.len() - 1].strip_prefix('-')
        {
            quote.suffix = Some(folded(s)?);
            parts.pop();
        }
        match parts[..] {
            [start] => quote.start = folded(start)?,
            [start, end] => (quote.start, quote.end) = (folded(start)?, Some(folded(end)?)),
            _ => return None,
        }
        Some(quote)
    }
}

/// `s` with its `%` escapes read; one that isn't an escape stays as it is.
fn percent_decoded(s: &str) -> String {
    let mut out = Vec::with_capacity(s.len());
    let mut rest = s.as_bytes();
    while let [b, after @ ..] = rest {
        let hex = |d: u8| char::from(d).to_digit(16);
        if let (b'%', [a, b, after @ ..]) = (b, after)
            && let (Some(a), Some(b)) = (hex(*a), hex(*b))
        {
            out.push((a * 16 + b) as u8);
            rest = after;
        } else {
            out.push(*b);
            rest = after;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A page's text as laid out, block by block, to look for quotes in.
struct Blocks(Vec<Folded>);

/// A place in it: the block, and the character.
type Place = (usize, usize);

impl Blocks {
    /// The first `query` from `from` on, each end at a word's edge where `edges` says so.
    fn find(&self, query: &Folded, from: Place, edges: Edges) -> Option<(usize, Range<usize>)> {
        (from.0..self.0.len()).find_map(|b| {
            let at = if b == from.0 { from.1 } else { 0 };
            Some((b, self.0[b].find(query, at, edges)?))
        })
    }

    /// `query`, when it's what comes next after `from`, over white space and into the next block.
    fn next(&self, query: &Folded, from: Place, edges: Edges) -> Option<(usize, Range<usize>)> {
        let (b, at) =
            (from.0..self.0.len()).find_map(|b| Some((b, self.0[b].word(if b == from.0 { from.1 } else { 0 })?)))?;
        Some((b, self.0[b].at(query, at, edges)?))
    }

    /// Where the page first has what `q` quotes.
    fn quoted(&self, q: &Quote) -> Option<[Place; 2]> {
        // The text's last word is whole unless a suffix goes on with it.
        let whole = q.suffix.is_none();
        let suffixed = |at: Place| {
            let edges = Edges {
                start: false,
                end: true,
            };
            q.suffix.as_ref().is_none_or(|s| self.next(s, at, edges).is_some())
        };
        let edges = Edges {
            start: true,
            end: whole || q.end.is_some(),
        };
        let mut from = (0, 0);
        loop {
            let (b, m) = match &q.prefix {
                None => self.find(&q.start, from, edges)?,
                Some(p) => {
                    let (b, m) = self.find(
                        p,
                        from,
                        Edges {
                            start: true,
                            end: false,
                        },
                    )?;
                    from = (b, m.start + 1);
                    // It may be right against the prefix, in the middle of a word.
                    let edges = Edges { start: false, ..edges };
                    match self.next(&q.start, (b, m.end), edges) {
                        Some(found) => found,
                        None => continue,
                    }
                }
            };
            if q.prefix.is_none() {
                from = (b, m.start + 1);
            }
            let start = (b, m.start);
            let mut end = (b, m.end);
            let Some(last) = &q.end else {
                if suffixed(end) {
                    return Some([start, end]);
                }
                continue;
            };
            loop {
                let (b, m) = self.find(
                    last,
                    end,
                    Edges {
                        start: true,
                        end: whole,
                    },
                )?;
                end = (b, m.end);
                if suffixed(end) {
                    return Some([start, end]);
                }
            }
        }
    }
}

impl Document {
    /// Goes where a link's `fragment` leads (what's after the address's `#`), once the page is laid out: it makes
    /// the element it names (by `id`, or an `a`'s `name`) the page's `:target`, and scrolls the containers it's in to
    /// show it. A fragment may quote text of the page instead, as Chrome's "Copy link to highlight" makes them:
    /// `:~:text=start,end`, with `prefix-,` before and `,-suffix` after to tell it from others like it, and
    /// `&text=` for more. That text is marked for `::target-text` to style ([`TextMark::Target`]), and the element
    /// it's in is the target; where the page doesn't have it, the fragment leads to the element it names, if any.
    ///
    /// Returns where that is on the page, as [`Document::scroll_into_view`] does, for a host that scrolls the page to
    /// show it too. `None` when it leads nowhere: a host goes to the top of the page for an empty one, or `top`. The
    /// target and marks of a fragment followed before are gone either way.
    ///
    /// ```
    /// use ruin::document::{Document, Viewport};
    ///
    /// let mut doc = Document::from_html("a.html", "<html><body><p id='p'>The quick brown fox jumps</p></body></html>");
    /// doc.update(Viewport { width: 400.0, height: 300.0, auto_height: false });
    /// assert!(doc.follow_fragment(":~:text=quick,fox").is_some());
    /// assert_eq!(doc.target(), doc.element_by_id("p"));
    /// ```
    pub fn follow_fragment(&mut self, fragment: &str) -> Option<Rect> {
        let (name, directive) = fragment.split_once(DIRECTIVE).unwrap_or((fragment, ""));
        let quotes: Vec<Quote> = directive
            .split('&')
            .filter_map(|d| Quote::parse(d.strip_prefix("text=")?))
            .collect();
        let found = self.quoted_text(&quotes);
        let first = found.first().copied();
        self.mark_text(TextMark::Target, found);
        let Some(first) = first else {
            let named = self.named_element(name);
            self.set_target(named);
            return self.scroll_into_view(named?);
        };
        let around = self.element_around(&first);
        self.set_target(around);
        self.scroll_text_into_view(&first)
    }

    /// Where the page has what each of `quotes` does, but those it hasn't.
    fn quoted_text(&self, quotes: &[Quote]) -> Vec<TextRange> {
        let (false, Some((frame, _))) = (quotes.is_empty(), self.current.as_ref()) else {
            return Vec::new();
        };
        let (texts, blocks): (Vec<usize>, Vec<Folded>) = frame
            .layout
            .texts
            .iter()
            .enumerate()
            .filter(|(_, t)| visible(&frame.styles, t))
            .map(|(i, t)| (i, Folded::new(&t.content.text)))
            .unzip();
        let blocks = Blocks(blocks);
        let mut placer = Placer::new(&self.tree, &frame.layout, &frame.styles);
        let mut source = |(b, chars): (usize, Range<usize>)| placer.source(texts[b], blocks.0[b].bytes(&chars));
        quotes
            .iter()
            .filter_map(|q| {
                let [start, end] = blocks.quoted(q)?;
                Some(TextRange {
                    start: source((start.0, start.1..start.1 + 1))?.start,
                    end: source((end.0, end.1 - 1..end.1))?.end,
                })
            })
            .collect()
    }

    /// The element a link's fragment names: by its `id`, or an `a`'s `name`, as written or with its `%` escapes read.
    fn named_element(&self, fragment: &str) -> Option<NodeId> {
        let named = |name: &str| {
            self.element_by_id(name).or_else(|| {
                let (a, attr) = (self.atoms.get("a")?, self.atoms.get("name")?);
                self.tree.descendants(self.tree.root()).find(|&n| {
                    self.tree
                        .element(n)
                        .is_some_and(|e| e.tag == a && e.attr(attr).is_some_and(|v| v.value.as_str() == name))
                })
            })
        };
        if fragment.is_empty() {
            return None;
        }
        named(fragment).or_else(|| named(&percent_decoded(fragment)))
    }

    /// The innermost element that has all of `range` in it.
    fn element_around(&self, range: &TextRange) -> Option<NodeId> {
        let has_end = |&n: &NodeId| self.tree.ancestors(range.end.node).any(|e| e == n);
        self.tree
            .ancestors(range.start.node)
            .filter(|&n| self.tree.element(n).is_some())
            .find(has_end)
    }
}
