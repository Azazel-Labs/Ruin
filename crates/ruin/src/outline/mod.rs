//! What a page is, as plain values that outlive it: its elements ([`outline`]), one of them ([`details`]), its problems
//! ([`problems`]). The inspector shows them ([`crate::reflector`]), and an app on another device sends them to it
//! ([`crate::remote`]).

use std::fmt::Write as _;

use crate::document::{Document, NodeId, Rect, User};
use crate::style::computed::{Display, PointerEvents, Visibility};

mod boxes;
pub(crate) mod cascade;
mod css;
pub(crate) mod events;
pub(crate) mod motion;
mod source;
#[cfg(feature = "remote")]
pub(crate) mod wire;

// The two for showing sites are the inspector's.
#[cfg_attr(not(feature = "reflector"), allow(unused_imports))]
pub use boxes::BoxSizes;
pub use source::{BuiltBy, SourceLocation, built_by, full_site, short_site, source_location, tidy_path};

/// One element of a page's outline.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub node: NodeId,
    /// How many elements it's in.
    pub depth: u16,
    /// `tag#id.class`, and the start of its text when that's all it holds.
    pub label: String,
    /// Where the app's code built it, when it says and the element is the widget it built (not one of the
    /// widget's parts): `main.rs:42:9`.
    pub site: String,
    /// Whether it holds elements.
    pub kids: bool,
    /// Whether the panel shows the rows under it: in `outline`'s lines, whether it has any.
    pub open: bool,
    /// Whether the panel's filter shows it only because a row it holds matched.
    pub dim: bool,
}

/// What `details` says of an element.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Details {
    /// `tag#id.class`.
    pub selector: String,
    /// Where the element was authored; runtime-created elements have no markup source.
    pub source: Option<SourceLocation>,
    /// Where the app's code built it, and the containers around it.
    pub built: BuiltBy,
    /// Where it's drawn, in page pixels, when it is.
    pub rect: Option<Rect>,
    /// What its box is made of, when it has one.
    pub sizes: Option<BoxSizes>,
    /// Its current attributes, including runtime changes.
    pub attrs: Vec<(String, String)>,
    /// The computed values of the properties that most often explain where a box went and how it looks.
    pub style: Vec<(&'static str, String)>,
    /// The start of its text.
    pub text: String,
    /// What it is right now, as words: `focused`, `focusable`, `hovered`, `disabled`, `hidden`, `not displayed`,
    /// `clips`, `passes the pointer` (`pointer-events: none`), `drawn by the app` (`appearance: host()`). The details show them on one line.
    pub state: Vec<&'static str>,
}

/// How much of an element's text a label or the details show.
const TEXT_SHOWN: usize = 40;

/// The page's elements in document order, each with its depth: its outline.
pub fn outline(page: &Document) -> Vec<Line> {
    let tree = page.tree();
    let mut lines = Vec::new();
    let mut stack = vec![(tree.root(), 0u16)];
    while let Some((n, depth)) = stack.pop() {
        if tree.element(n).is_some() {
            let mut label = page.selector(n);
            let text = own_text(page, n);
            if !text.is_empty() {
                _ = write!(label, " \u{201c}{text}\u{201d}");
            }
            let site = page.site(n).map(short_site).unwrap_or_default();
            lines.push(Line {
                node: n,
                depth,
                label,
                site,
                kids: false,
                open: false,
                dim: false,
            });
        }
        let below = if tree.element(n).is_some() { depth + 1 } else { depth };
        let kids: Vec<NodeId> = tree.children(n).collect();
        stack.extend(kids.into_iter().rev().map(|k| (k, below)));
    }
    for i in 0..lines.len() {
        let kids = lines.get(i + 1).is_some_and(|next| next.depth > lines[i].depth);
        lines[i].kids = kids;
        lines[i].open = kids;
    }
    lines
}

/// The text of an element that holds only text, cut short.
fn own_text(page: &Document, node: NodeId) -> String {
    let tree = page.tree();
    let mut kids = tree.children(node);
    match (kids.next(), kids.next()) {
        (Some(only), None) => tree
            .get(only)
            .and_then(|n| n.text())
            .map(|t| clip(t.trim(), TEXT_SHOWN))
            .unwrap_or_default(),
        _ => String::new(),
    }
}

pub(crate) fn clip(text: &str, chars: usize) -> String {
    let mut out: String = text.chars().take(chars).collect();
    if text.chars().nth(chars).is_some() {
        out.push('\u{2026}');
    }
    out
}

/// What there is to say of element `node`: its markup origin, drawn box, current attributes and computed style. Its style is
/// the live frame's: empty before the page's first update.
pub fn details(page: &Document, node: NodeId) -> Details {
    let tree = page.tree();
    let Some(e) = tree.element(node) else {
        return Details::default();
    };
    let atoms = page.atoms();
    let attrs = e
        .attrs
        .iter()
        .map(|a| (atoms.name(a.name).to_owned(), a.value.to_string()))
        .collect();
    let mut text = String::new();
    for d in tree.descendants(node) {
        if let Some(t) = tree.get(d).and_then(|n| n.text()) {
            text.push_str(t);
            if text.chars().count() > TEXT_SHOWN {
                break;
            }
        }
    }
    let computed = page.current().and_then(|f| f.styles.get(node));
    let mut state = Vec::new();
    if page.focused(User::FIRST) == Some(node) {
        state.push("focused");
    } else if page.is_focusable(node) {
        state.push("focusable");
    }
    if page
        .hovered(User::FIRST)
        .is_some_and(|h| h == node || tree.is_inside(h, node))
    {
        state.push("hovered");
    }
    if e.attrs.iter().any(|a| atoms.name(a.name) == "disabled") {
        state.push("disabled");
    }
    if let Some(s) = computed {
        if s.display == Display::None {
            state.push("not displayed");
        } else if s.visibility != Visibility::Visible {
            state.push("hidden");
        }
        if s.clips() {
            state.push("clips");
        }
        if s.pointer_events == PointerEvents::None {
            state.push("passes the pointer");
        }
    }
    let host = page.host_control(node);
    if host.is_some() {
        state.push("drawn by the app");
    }
    let mut style = computed
        .map(|s| {
            vec![
                (
                    "display",
                    match s.layout_name() {
                        Some(name) => format!("-ruin-layout({name})"),
                        None => css::keyword(&s.display),
                    },
                ),
                ("position", css::keyword(&s.position)),
                ("width", css::size(&s.width)),
                ("height", css::size(&s.height)),
                ("margin", css::sides(&s.margin, css::length_auto)),
                ("padding", css::sides(&s.padding, css::length)),
                ("border-width", css::sides(&css::border_widths(s), css::length)),
                ("flex-direction", css::keyword(&s.flex_direction)),
                (
                    "gap",
                    format!(
                        "{} {}",
                        s.row_gap.as_ref().map_or_else(|| "normal".into(), css::length),
                        s.column_gap.as_ref().map_or_else(|| "normal".into(), css::length)
                    ),
                ),
                (
                    "overflow",
                    format!("{} {}", css::keyword(&s.overflow_x), css::keyword(&s.overflow_y)),
                ),
                ("color", css::color(&s.color)),
                ("background-color", css::color_value(&s.background_color)),
                (
                    "font",
                    format!(
                        "{} {}px {}",
                        s.font_weight,
                        css::num(s.font_size),
                        css::families(&s.font_family)
                    ),
                ),
                ("opacity", css::num(s.opacity)),
                ("transform", css::transform(&s.transform)),
                ("visibility", css::keyword(&s.visibility)),
                ("pointer-events", css::keyword(&s.pointer_events)),
            ]
        })
        .unwrap_or_default();
    if let Some(look) = computed.and_then(|s| s.look()) {
        let value = match &host {
            Some(c) => c
                .value
                .map_or_else(|| "none".into(), |v| format!("{}%", css::num(v * 100.0))),
            None => "no app draws it".into(),
        };
        style.push(("appearance", format!("host({look})")));
        style.push(("the look's value", value));
    }
    Details {
        selector: page.selector(node),
        source: source_location(page, node),
        built: built_by(page, node),
        rect: page.drawn_rect(node),
        sizes: boxes::box_sizes(page, node),
        attrs,
        style,
        text: clip(text.trim(), TEXT_SHOWN),
        state,
    }
}

/// The page's problems, one line each: `error unknown-property: ..`.
pub fn problems(page: &Document) -> Vec<String> {
    let mut all = page.diagnostics();
    if let Some(f) = page.current() {
        all.extend(f.diagnostics.iter().cloned());
    }
    all.iter()
        .map(|d| format!("{} {}: {}", d.severity.as_str(), d.code, d.message))
        .collect()
}
