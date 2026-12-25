//! Highlighted text: what users selected on the page, the text the app highlights under a name (`::highlight(name)`),
//! marks as misspelled or ungrammatical (`::spelling-error`, `::grammar-error`), and what a link's text fragment led
//! to (`::target-text`). Each is drawn as the page's rules for its pseudo-element say, over the text as it is.

use std::ops::Range;
use std::sync::{Arc, LazyLock};

use crate::dom::Tree;
use crate::layout::LayoutResult;
use crate::paint::Highlight;
use crate::style::Styles;
use crate::style::computed::{Decoration, DecorationStyle, Decorations, HighlightStyle, SkipInk, UnderlinePosition};
use crate::style::selector::PseudoElement;
use crate::style::values::Color;

use crate::document::Document;
use crate::document::field::Selected;
use crate::document::select::{self, COLORS, Selections};
use crate::document::text_range::{Placer, TextRange};

#[cfg(test)]
mod tests;

/// What an app marks text as, for the page's rules to style: see [`Document::mark_text`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextMark {
    /// `::spelling-error`: a wavy red underline unless the page says otherwise.
    Misspelled,
    /// `::grammar-error`: a wavy green underline unless the page says otherwise.
    Ungrammatical,
    /// `::target-text`: what a link's `#:~:text=` names, on lilac unless the page says otherwise. Set by
    /// [`Document::follow_fragment`] too.
    Target,
}

/// Text highlighted in one way.
#[derive(Clone, Debug, PartialEq)]
struct Marked {
    kind: PseudoElement,
    /// Among those of `::highlight()`: the higher on top, and of two alike the one set later.
    priority: i32,
    ranges: Vec<TextRange>,
}

/// The text an app highlights.
#[derive(Debug, Default)]
pub(crate) struct Marks {
    /// From the lowest to the topmost.
    list: Vec<Marked>,
}

impl Marks {
    pub(crate) fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// Makes `ranges` what's marked as `kind`. Returns whether that changed anything.
    fn set(&mut self, kind: PseudoElement, priority: i32, ranges: Vec<TextRange>) -> bool {
        let old = self.list.iter().position(|m| m.kind == kind);
        if let Some(i) = old
            && self.list[i].priority == priority
            && !ranges.is_empty()
        {
            let same = self.list[i].ranges == ranges;
            self.list[i].ranges = ranges;
            return !same;
        }
        if let Some(i) = old {
            self.list.remove(i);
        }
        if ranges.is_empty() {
            return old.is_some();
        }
        let at = self
            .list
            .partition_point(|m| (layer(m.kind), m.priority) <= (layer(kind), priority));
        self.list.insert(at, Marked { kind, priority, ranges });
        true
    }
}

/// How far up a kind of highlight is drawn, as CSS has them: the app's own lowest, a selection on top.
fn layer(kind: PseudoElement) -> u8 {
    match kind {
        PseudoElement::GrammarError => 1,
        PseudoElement::SpellingError => 2,
        PseudoElement::TargetText => 3,
        PseudoElement::Selection => 4,
        _ => 0,
    }
}

/// How a kind of highlight is drawn where the page says nothing, as browsers do.
fn default_style(kind: PseudoElement) -> HighlightStyle {
    static WAVY: LazyLock<[Arc<Decoration>; 2]> = LazyLock::new(|| {
        [0xe0_1b_24, 0x1a_8f_3c].map(|color| {
            Arc::new(Decoration {
                color: Color::from_hex(color),
                style: DecorationStyle::Wavy,
                thickness: Some(1.0),
                font: None,
                offset: None,
                position: UnderlinePosition::default(),
                skip_ink: SkipInk::None,
            })
        })
    });
    let line = |i: usize| HighlightStyle {
        lines: Some(Decorations {
            underline: Some(WAVY[i].clone()),
            ..Decorations::default()
        }),
        ..HighlightStyle::default()
    };
    match kind {
        PseudoElement::SpellingError => line(0),
        PseudoElement::GrammarError => line(1),
        PseudoElement::TargetText => HighlightStyle {
            color: Some(Color::BLACK),
            background: Some(Color::from_hex(0xe9_d2_fd)),
            ..HighlightStyle::default()
        },
        _ => HighlightStyle::default(),
    }
}

/// `own`, a page's style for a kind of highlight, over `default`: a page that sets either color sets both.
fn over(own: Option<&HighlightStyle>, default: &HighlightStyle) -> HighlightStyle {
    let Some(own) = own else { return default.clone() };
    let mut s = own.clone();
    if !own.sets_colors() {
        (s.color, s.background) = (default.color, default.background);
    }
    if s.lines.is_none() {
        s.lines.clone_from(&default.lines);
    }
    s
}

/// Works out what's highlighted in `layout`, in order of text and then from the lowest to the topmost.
pub(crate) fn highlights(
    selections: &Selections,
    fields: &[Selected],
    marks: &Marks,
    tree: &Tree,
    layout: &LayoutResult,
    styles: &Styles,
) -> Vec<Highlight> {
    let mut now = Vec::new();
    // Highlights bytes `range` of text `i` as each element's rules for `kind` say, together where they agree: of `any`
    // text, or only what a user may select on the page.
    let mut add = |i: usize, range: Range<usize>, kind: PseudoElement, any: bool, default: &HighlightStyle| {
        let first = now.len();
        let content = &layout.texts[i].content;
        for run in content.runs.iter() {
            let (from, to) = (run.range.start.max(range.start), run.range.end.min(range.end));
            if from >= to {
                continue;
            }
            let Some(style) = content
                .run_styles
                .get(run.style as usize)
                .and_then(|r| styles.get(r.node))
            else {
                continue;
            };
            if !any && !select::selectable_style(style) {
                continue;
            }
            let style = over(style.highlight(kind), default);
            if style == HighlightStyle::default() {
                continue;
            }
            match now[first..].last_mut() {
                Some(Highlight { range, style: s, .. }) if range.end as usize == from && *s == style => {
                    range.end = to as u32;
                }
                _ => now.push(Highlight {
                    text: i as u32,
                    range: from as u32..to as u32,
                    style,
                }),
            }
        }
    };
    if !marks.is_empty() {
        let mut placer = Placer::new(tree, layout, styles);
        for m in &marks.list {
            let default = default_style(m.kind);
            for r in &m.ranges {
                for (i, range) in placer.place(r) {
                    add(i, range, m.kind, true, &default);
                }
            }
        }
    }
    let users = |u: usize| HighlightStyle {
        background: Some(Color::from_hex(COLORS[u]).with_alpha(0.35)),
        ..HighlightStyle::default()
    };
    for f in fields {
        if let Some(i) = layout.texts.iter().position(|t| t.owner == f.inner) {
            add(i, f.range.clone(), PseudoElement::Selection, true, &users(f.user));
        }
    }
    for (u, s) in selections.each() {
        let default = users(u);
        for (i, range) in select::ranges(layout, styles, s) {
            let range = range.start as usize..range.end as usize;
            add(i, range, PseudoElement::Selection, false, &default);
        }
    }
    now.sort_by_key(|h| h.text);
    now
}

/// Makes `now` what `out` highlights, and pushes onto `changed` each text whose highlights aren't what they were.
/// Returns whether any changed.
pub(crate) fn replace(now: Vec<Highlight>, out: &mut Vec<Highlight>, changed: &mut Vec<usize>) -> bool {
    if now == *out {
        return false;
    }
    let (mut i, mut j) = (0, 0);
    while i < out.len() || j < now.len() {
        let t = match (out.get(i), now.get(j)) {
            (Some(a), Some(b)) => a.text.min(b.text),
            (Some(a), None) => a.text,
            (None, Some(b)) => b.text,
            (None, None) => break,
        };
        let a = out[i..].iter().take_while(|h| h.text == t).count();
        let b = now[j..].iter().take_while(|h| h.text == t).count();
        if out[i..i + a] != now[j..j + b] {
            changed.push(t as usize);
        }
        i += a;
        j += b;
    }
    *out = now;
    true
}

impl Document {
    /// Highlights `ranges` of the page's text as the page's rules for `::highlight(name)` say, in place of what was
    /// highlighted under that name; none takes the highlight away. Text a page draws in many colors (code, a log)
    /// needs no element for each, and what [`Document::find_text`] finds is highlighted without changing the page.
    /// Nothing is laid out again. Returns whether it changed.
    ///
    /// ```
    /// use ruin::document::Document;
    ///
    /// let mut doc = Document::from_html("a.html", r#"<html><head><style>
    ///     ::highlight(found) { background-color: gold; color: black }
    /// </style></head><body><p>A needle in a haystack</p></body></html>"#);
    /// doc.update(ruin::document::Viewport { width: 300.0, height: 100.0, auto_height: false });
    /// let found = doc.find_text("needle");
    /// assert!(doc.highlight("found", found));
    /// ```
    pub fn highlight(&mut self, name: &str, ranges: Vec<TextRange>) -> bool {
        self.highlight_over(name, 0, ranges)
    }

    /// [`Document::highlight`], drawn over the highlights of lower `priority` where they overlap (those of the same,
    /// in the order they were first set).
    pub fn highlight_over(&mut self, name: &str, priority: i32, ranges: Vec<TextRange>) -> bool {
        let name = self.atoms.intern(name);
        self.mark(PseudoElement::Highlight(name), priority, ranges)
    }

    /// Marks `ranges` of the page's text as what a spelling or grammar checker found, or a link leads to, in place
    /// of what was marked so; none takes the marks away. Returns whether it changed.
    pub fn mark_text(&mut self, mark: TextMark, ranges: Vec<TextRange>) -> bool {
        let kind = match mark {
            TextMark::Misspelled => PseudoElement::SpellingError,
            TextMark::Ungrammatical => PseudoElement::GrammarError,
            TextMark::Target => PseudoElement::TargetText,
        };
        self.mark(kind, 0, ranges)
    }

    fn mark(&mut self, kind: PseudoElement, priority: i32, ranges: Vec<TextRange>) -> bool {
        let changed = self.marks.set(kind, priority, ranges);
        self.selections.stale |= changed;
        changed
    }
}
