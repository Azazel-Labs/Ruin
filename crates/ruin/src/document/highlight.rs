//! Highlighted text: what users selected on the page, the text the app highlights under a name (`::highlight(name)`) or
//! marks as a spelling or grammar error (`::spelling-error`, `::grammar-error`), and what a link's text fragment led to
//! (`::target-text`). Each is drawn as the page's rules for it say, over the text as it is.

use ruin_css::sort::Sort as _;
use std::ops::Range;
use std::sync::{Arc, LazyLock};

use crate::dom::{Atom, Diagnostic, NodeId, Tree};
use crate::hash::{FastSet, SlimMap};
use crate::layout::LayoutResult;
use crate::paint::Highlight;
use crate::style::computed::{
    ComputedStyle, Decoration, DecorationStyle, Decorations, SkipInk, UnderlinePosition, Visibility,
};
use crate::style::values::Color;
use crate::style::{CascadeInput, HighlightKind, HighlightStyle, Styles, highlight_styles};
use crate::{Change, SetError};

use crate::document::Document;
use crate::document::select::{COLORS, Selections, ranges, selectable_style};
use crate::document::text_range::{Placer, TextRange};

#[cfg(test)]
mod tests;

/// What an app marks text as, for the page's rules to style: see [`Document::set_text_marks`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextMark {
    /// `::spelling-error`: a wavy red underline unless the page says otherwise.
    SpellingError,
    /// `::grammar-error`: a wavy green underline unless the page says otherwise.
    GrammarError,
    /// `::target-text`: what a link's `#:~:text=` quotes, on lilac unless the page says otherwise.
    /// [`Document::follow_fragment`] sets it too.
    Target,
}

/// Text marked in one way.
#[derive(Debug)]
struct Marked {
    kind: HighlightKind,
    /// How many highlights were there before it first had text: of two alike, the later one is on top.
    nth: u64,
    ranges: Vec<TextRange>,
}

/// The text an app marks.
#[derive(Debug, Default)]
pub(crate) struct TextMarks {
    /// From the lowest to the topmost.
    list: Vec<Marked>,
    /// How many there have been.
    count: u64,
    /// Those of names, which may have one before they have text. A name without is of 0.
    priorities: SlimMap<Atom, i32>,
}

impl TextMarks {
    pub(crate) fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// Makes `ranges` what's marked as `kind`. Returns whether they weren't.
    fn set(&mut self, kind: HighlightKind, ranges: &[TextRange]) -> bool {
        match self.list.iter().position(|m| m.kind == kind) {
            Some(i) if self.list[i].ranges == ranges => false,
            Some(i) if ranges.is_empty() => {
                self.list.remove(i);
                true
            }
            Some(i) => {
                self.list[i].ranges = ranges.to_vec();
                true
            }
            None if ranges.is_empty() => false,
            None => {
                self.count += 1;
                self.list.push(Marked {
                    kind,
                    nth: self.count,
                    ranges: ranges.to_vec(),
                });
                self.sort();
                true
            }
        }
    }

    /// Puts the app's own highlights lowest, by priority, and then the others in the order CSS has them in.
    fn sort(&mut self) {
        let priorities = &self.priorities;
        self.list.order_by_key(|m| match m.kind {
            HighlightKind::Named(name) => (None, priorities.get(&name).copied().unwrap_or(0), m.nth),
            kind => (Some(kind), 0, m.nth),
        });
    }
}

/// How a kind of highlight is drawn where the page says nothing, as browsers do.
fn default_style(kind: HighlightKind) -> HighlightStyle {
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
        HighlightKind::SpellingError => line(0),
        HighlightKind::GrammarError => line(1),
        HighlightKind::TargetText => HighlightStyle {
            ink: Some(Color::BLACK),
            background: Some(Color::from_hex(0xe9_d2_fd)),
            ..HighlightStyle::default()
        },
        HighlightKind::Named(_) | HighlightKind::Selection => HighlightStyle::default(),
    }
}

/// `own`, a page's style for a kind of highlight, over `default`: a page that sets either color sets both.
fn over(own: Option<&HighlightStyle>, default: &HighlightStyle) -> HighlightStyle {
    let Some(own) = own else { return default.clone() };
    let mut s = own.clone();
    if !own.sets_colors() {
        (s.ink, s.background) = (default.ink, default.background);
    }
    if s.lines.is_none() {
        s.lines.clone_from(&default.lines);
    }
    s
}

/// Bytes of a laid-out text that are highlighted in one way.
struct Lit {
    kind: HighlightKind,
    text: usize,
    range: Range<usize>,
    /// Which style of those without a rule's it has.
    default: usize,
    /// Which text of it shows it.
    shows: Shows,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shows {
    /// All, as in a text field.
    All,
    /// What the user can select on the page.
    Selectable,
    /// What's drawn.
    Visible,
}

/// The text `marks` has in `layout`: in each the bytes in order, those of several ranges once.
fn marked(
    marks: &TextMarks,
    input: &CascadeInput<'_>,
    layout: &LayoutResult,
    styles: &Styles,
    defaults: &mut Vec<HighlightStyle>,
) -> Vec<Lit> {
    let mut out: Vec<Lit> = Vec::new();
    if marks.is_empty() {
        return out;
    }
    let mut placer = Placer::new(input.tree, layout, styles);
    for m in &marks.list {
        // One nothing draws.
        if matches!(m.kind, HighlightKind::Named(_)) && !input.index.styles_highlight(m.kind) {
            continue;
        }
        defaults.push(default_style(m.kind));
        let mut places: Vec<(usize, Range<usize>)> = m.ranges.iter().flat_map(|r| placer.place(r)).collect();
        places.order_by_key(|(text, r)| (*text, r.start, r.end));
        let first = out.len();
        for (text, range) in places {
            match out[first..].last_mut() {
                Some(l) if l.text == text && range.start < l.range.end => l.range.end = l.range.end.max(range.end),
                _ => out.push(Lit {
                    kind: m.kind,
                    text,
                    range,
                    default: defaults.len() - 1,
                    shows: Shows::Visible,
                }),
            }
        }
    }
    out
}

/// The elements `l` is in that show it, each with the bytes in it.
fn elements<'a>(
    l: &'a Lit,
    tree: &'a Tree,
    layout: &'a LayoutResult,
    styles: &'a Styles,
) -> impl Iterator<Item = (NodeId, Range<usize>)> + 'a {
    let t = &layout.texts[l.text];
    let all = &t.content.runs;
    let first = all.partition_point(|r| r.range.end <= l.range.start);
    let runs = all[first..].iter().take_while(|r| r.range.start < l.range.end);
    runs.filter_map(move |r| {
        let node = t.node_of(r.style)?;
        let is = |shows: fn(&ComputedStyle) -> bool| styles.get(node).is_some_and(shows);
        let shown = match l.shows {
            Shows::All => true,
            Shows::Selectable => is(selectable_style),
            Shows::Visible => is(|s| s.visibility == Visibility::Visible),
        };
        let range = r.range.start.max(l.range.start)..r.range.end.min(l.range.end);
        // Text in a `::first-line` is highlighted as the rest of its element's is.
        (shown && !range.is_empty()).then(|| (tree.out_of_line(node), range))
    })
}

/// Works out what's highlighted in `layout` into `out`, in order of text and in each from the lowest to the topmost, and
/// pushes onto `changed` each text whose highlights aren't what they were. Returns whether any changed. `input` is what
/// the page's rules for highlights are matched with.
pub(crate) fn highlights(
    (selections, marks): (&Selections, &TextMarks),
    input: CascadeInput<'_>,
    layout: &LayoutResult,
    styles: &mut Styles,
    diagnostics: &mut Vec<Diagnostic>,
    out: &mut Vec<Highlight>,
    changed: &mut Vec<usize>,
) -> bool {
    if !selections.any() && marks.is_empty() {
        return replace(Vec::new(), out, changed);
    }
    // A field's selection no rule colors is a box of the field's.
    let mut defaults = vec![HighlightStyle::default()];
    let mut lit = marked(marks, &input, layout, styles, &mut defaults);
    let mut select = |text, range: Range<u32>, default, shows| {
        lit.push(Lit {
            kind: HighlightKind::Selection,
            text,
            range: range.start as usize..range.end as usize,
            default,
            shows,
        });
    };
    for (u, s) in selections.users.iter().enumerate() {
        let Some(s) = s else { continue };
        defaults.push(HighlightStyle {
            background: Some(Color::from_hex(COLORS[u]).with_alpha(0.35)),
            ..HighlightStyle::default()
        });
        for (i, range) in ranges(layout, styles, s) {
            select(i, range, defaults.len() - 1, Shows::Selectable);
        }
    }
    for s in &selections.fields {
        if let Some(i) = layout.texts.iter().position(|t| t.owner == s.inner) {
            select(i, s.range.clone(), 0, Shows::All);
        }
    }
    let tree = input.tree;
    // Each kind's rules are matched once for each element it's in.
    let mut seen = FastSet::default();
    let mut wanted: Vec<(HighlightKind, NodeId)> = Vec::new();
    for l in lit.iter().filter(|l| input.index.styles_highlight(l.kind)) {
        let nodes = elements(l, tree, layout, styles).map(|(node, _)| (l.kind, node));
        wanted.extend(nodes.filter(|&w| seen.insert(w)));
    }
    let found = highlight_styles(input, styles, &wanted, diagnostics);
    let found: SlimMap<(HighlightKind, NodeId), HighlightStyle> = wanted.into_iter().zip(found).collect();
    let mut now: Vec<Highlight> = Vec::new();
    for l in &lit {
        let first = now.len();
        for (node, range) in elements(l, tree, layout, styles) {
            let style = over(found.get(&(l.kind, node)), &defaults[l.default]);
            if !style.is_set() {
                continue;
            }
            match now[first..].last_mut() {
                Some(h) if h.range.end as usize == range.start && h.style == style => h.range.end = range.end as u32,
                _ => now.push(Highlight {
                    text: l.text as u32,
                    range: range.start as u32..range.end as u32,
                    style,
                }),
            }
        }
    }
    now.order_by_key(|h| h.text);
    replace(now, out, changed)
}

/// Makes `now` what `out` highlights, and pushes onto `changed` each text whose highlights aren't what they were.
/// Returns whether any changed.
fn replace(now: Vec<Highlight>, out: &mut Vec<Highlight>, changed: &mut Vec<usize>) -> bool {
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
    /// Highlights `ranges` of the page's text as its rules for `::highlight(name)` say, in place of what was highlighted
    /// under that name; none takes the highlight away. Text a page draws in many colors (code, a log) needs no element
    /// for each, and what [`Document::find_text`] finds is highlighted without changing the page. Nothing is laid out
    /// again. Where highlights overlap, see [`Document::set_highlight_priority`].
    ///
    /// Fails with [`SetError::Gone`] when a range is in a node that was removed, and with [`SetError::Invalid`] when the
    /// name is empty, or a range starts or ends past the end of its text or inside a character. A highlight then stays as
    /// it was.
    ///
    /// ```
    /// use ruin::{Change, Document, Viewport};
    ///
    /// let mut doc = Document::from_html("a.html", r#"<html><head><style>
    ///     ::highlight(found) { background-color: gold; color: black }
    /// </style></head><body><p>A needle in a haystack</p></body></html>"#);
    /// doc.update(Viewport { width: 300.0, height: 100.0, auto_height: false });
    /// let found = doc.find_text("needle");
    /// assert_eq!(doc.set_highlight("found", &found), Change::Changed);
    /// assert_eq!(doc.set_highlight("found", &found), Change::Unchanged);
    /// ```
    pub fn set_highlight(&mut self, name: &str, ranges: &[TextRange]) -> Change {
        if name.is_empty() {
            return Change::Failed(SetError::Invalid);
        }
        let name = self.atoms.intern(name);
        self.mark_text(HighlightKind::Named(name), ranges)
    }

    /// Puts highlight `name` over those of a lower priority where they overlap, and under those of a higher one: 0 unless
    /// it's set, and of two alike the one highlighted later is on top. It's kept while the highlight has no text, so it
    /// may be set first. Fails with [`SetError::Invalid`] when the name is empty.
    pub fn set_highlight_priority(&mut self, name: &str, priority: i32) -> Change {
        if name.is_empty() {
            return Change::Failed(SetError::Invalid);
        }
        let name = self.atoms.intern(name);
        let was = match priority {
            0 => self.text_marks.priorities.remove(&name),
            _ => self.text_marks.priorities.insert(name, priority),
        };
        if was.unwrap_or(0) == priority {
            return Change::Unchanged;
        }
        self.text_marks.sort();
        self.selections.stale |= !self.text_marks.is_empty();
        Change::Changed
    }

    /// Marks `ranges` of the page's text as what a spelling or grammar checker found, or a link leads to, in place of
    /// what was marked so; none takes the marks away. The page's rules style them (`::spelling-error`,
    /// `::grammar-error`, `::target-text`). Fails as [`Document::set_highlight`] does.
    pub fn set_text_marks(&mut self, mark: TextMark, ranges: &[TextRange]) -> Change {
        let kind = match mark {
            TextMark::SpellingError => HighlightKind::SpellingError,
            TextMark::GrammarError => HighlightKind::GrammarError,
            TextMark::Target => HighlightKind::TargetText,
        };
        self.mark_text(kind, ranges)
    }

    fn mark_text(&mut self, kind: HighlightKind, ranges: &[TextRange]) -> Change {
        if let Err(why) = ranges.iter().try_for_each(|r| self.check_text(r)) {
            return Change::Failed(why);
        }
        let changed = self.text_marks.set(kind, ranges);
        self.selections.stale |= changed;
        Change::when(changed)
    }
}
