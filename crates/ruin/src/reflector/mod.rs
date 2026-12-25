//! Ruin's inspector: what's in a page, where each element is drawn, its attributes and computed style, and what's
//! wrong with the page, as data and as a panel built with Ruin's own widgets.
//!
//! The functions read a page: [`outline`] its elements, [`details`] one element, [`problems`] its diagnostics.
//! [`Reflector`] shows them in a separate document: its widgets never enter the inspected page's tree. It shows
//! the outline, the picked element's details and the page's problems. Optional event observation keeps an
//! independent bounded history without consuming the application's event log.
//!
//! ```
//! use ruin::document::{Document, Viewport};
//! use ruin::reflector::Reflector;
//!
//! let mut page = Document::from_html("app.html", "<body><h1 id=title>Hello</h1></body>");
//! let viewport = Viewport { width: 800.0, height: 600.0, auto_height: false };
//! page.update(viewport);
//!
//! let mut panel = Document::from_html("reflector.html", "<body><div id=panel></div></body>");
//! let root = panel.element_by_id("panel").unwrap();
//! let mut reflector = Reflector::mount(&mut panel, root).unwrap();
//!
//! // Each frame: the panel's input, then what it shows of the page (after an update that changed the page).
//! reflector.update(&mut panel);
//! // Pointing at the page picks what's drawn there.
//! let title = page.element_by_id("title").unwrap();
//! let at = page.element_rect(title).unwrap();
//! reflector.pick(&page, at.x + 4.0, at.y + 4.0);
//! reflector.inspect(&page);
//! assert_eq!(reflector.selected(), Some(title));
//! // Where the host draws the picked element's outline over the page.
//! assert_eq!(reflector.highlight(&page), Some(at));
//! ```

use std::collections::HashSet;
use std::fmt::Write as _;

use crate::document::{CodeSite, Document, EditError, EventKind, FocusFrom, NodeId, Rect, User};
use crate::style::computed::{Display, PointerEvents, Visibility};
use crate::widgets::{DockLayout, Reply, TreeMove, Ui, Var, ui};

use sections::{Problem, Row};

mod input;
pub use input::{InspectorInput, InspectorOverlay, InspectorRoute};

mod panel;
pub use panel::{InspectorPanel, PageHighlight, PanelPlace};
mod host;
pub use host::{PageFrame, PageInspector};

mod cascade;
mod editor;
pub use editor::{DEFAULT_EDITOR, editor_command, open_in_editor};
mod cost;
mod css;
mod frame;
mod motion;
#[cfg(feature = "remote")]
mod remote;
#[cfg(feature = "remote")]
pub use remote::{RemoteEnd, RemoteInspector};
mod sections;
mod trace;
mod tree;

mod source;
pub use source::{BuiltBy, SourceLocation, built_by, full_site, short_site, source_location, tidy_path};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_sections;

/// The panel's own styles, on top of the components' theme.
pub const STYLE: &str = include_str!("reflector.css");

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
    /// Whether the panel shows the rows under it: in [`outline`]'s lines, whether it has any.
    pub open: bool,
    /// Whether the panel's filter shows it only because a row it holds matched.
    pub dim: bool,
}

/// What [`details`] says of an element.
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

fn clip(text: &str, chars: usize) -> String {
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
                        Some(name) => format!("layout({name})"),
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
                        css::length(&s.row_gap),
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
        attrs,
        style,
        text: clip(text.trim(), TEXT_SHOWN),
        state,
    }
}

/// The details' line of code sites: `Built at main.rs:42:9`, or, for a part of a widget, the widget's.
fn built_line(d: &Details) -> String {
    match &d.built.site {
        Some(site) if d.built.own => format!("Built at {}", full_site(site)),
        Some(site) => format!("Part of a widget built at {}", full_site(site)),
        None => String::new(),
    }
}

/// Where the details' element was authored, as a site to open: when its markup came from a file (its name has
/// an extension), not a widget's template.
fn markup_site(d: &Details) -> Option<CodeSite> {
    let s = d.source.as_ref()?;
    std::path::Path::new(&s.name).extension()?;
    Some(CodeSite {
        file: s.name.clone().into(),
        line: s.line,
        column: s.column,
        function: None,
    })
}

/// Where an element built at runtime or by a widget's template was authored, when it isn't a file to open.
fn authored_line(d: &Details) -> String {
    match &d.source {
        Some(s) if markup_site(d).is_none() => format!("Authored at {}:{}:{}", s.name, s.line, s.column),
        Some(_) => String::new(),
        None if d.selector.is_empty() || d.built.site.is_some() => String::new(),
        None => "No markup source (created at runtime)".to_owned(),
    }
}

/// The containers around it: `In section.ru-window (main.rs:40:5) › div.ru-app (main.rs:38:5)`.
fn chain_line(d: &Details) -> String {
    let mut out = String::from("In ");
    for (i, (label, site)) in d.built.chain.iter().enumerate() {
        if i > 0 {
            out.push_str(" \u{203a} ");
        }
        _ = write!(out, "{label} ({})", short_site(site));
    }
    out
}

/// `v` CSS pixels as the panel shows them: to a tenth, without a trailing `.0`.
fn px(v: f32) -> String {
    let tenths = (v * 10.0).round() / 10.0;
    if tenths == tenths.trunc() {
        format!("{}", tenths as i64)
    } else {
        format!("{tenths:.1}")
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

/// An inspector panel, built with Ruin's widgets in a document of its own, showing a page: its outline, the
/// picked element's details, and its problems.
#[derive(Debug)]
pub struct Reflector {
    ui: Ui,
    selected: Var<Option<NodeId>>,
    picking: Var<bool>,
    /// The code site whose line was clicked, for the host to open.
    open_source: Var<Option<CodeSite>>,
    /// The whole outline; `lines` is the part of it shown.
    all: Var<Vec<Line>>,
    lines: Var<Vec<Line>>,
    closed: Var<HashSet<NodeId>>,
    filter: Var<String>,
    /// Whether the outline shows only the widgets the app's code built.
    widgets: Var<bool>,
    /// Whether picks find what's painted, `pointer-events: none` or not, instead of what takes the pointer.
    painted: Var<bool>,
    /// Whether the selection follows the page's keyboard focus, and the focus it last followed.
    follow: Var<bool>,
    followed: Option<Option<NodeId>>,
    shown: Var<Details>,
    found: Var<Vec<String>>,
    trace: trace::TraceView,
    cascade: cascade::CascadeView,
    motion: motion::MotionView,
    frame: frame::FrameView,
    cost: cost::CostView,
    /// The element the panel is built in: its width chooses the layout.
    root: NodeId,
    /// How the sections are laid out now, and how they were (or first are) in the other width.
    layout: Var<DockLayout>,
    other: DockLayout,
    /// Whether the panel is wide: its sections side by side.
    wide: bool,
    /// The section Ctrl+Tab last showed, as an index into the sections.
    cycled: usize,
}

impl Reflector {
    /// Builds the panel into element `root` of document `panel`, adding its styles.
    pub fn mount(panel: &mut Document, root: NodeId) -> Result<Reflector, EditError> {
        let mut ui = Ui::mount(panel, root)?;
        panel.set_stylesheet("ruin-reflector", STYLE);
        let selected = ui.var(None::<NodeId>);
        let picking = ui.var(false);
        let open_source = ui.var(None::<CodeSite>);
        let all = ui.var(Vec::<Line>::new());
        let lines = ui.var(Vec::<Line>::new());
        let closed = ui.var(HashSet::<NodeId>::new());
        let filter = ui.var(String::new());
        let widgets = ui.var(false);
        let painted = ui.var(false);
        let follow = ui.var(false);
        let shown = ui.var(Details::default());
        let found = ui.var(Vec::<String>::new());
        let layout = ui.var(sections::layout(false));
        let attrs = ui.var(Vec::<Row>::new());
        let style = ui.var(Vec::<Row>::new());
        let rows = ui.var(Vec::<Problem>::new());
        let picked = ui.var(false);
        // The toolbar stays at the top as the sections below it scroll.
        ui! { &mut ui, panel, root; [selected, picking, painted, follow, widgets, all, filter, found, layout]
            div.rf-head {
                div.rf-bar {
                    button.ru-button.rf-mode(class:on = picking.get(), title = "Point at the page to pick what's there") { "Pick" }
                        => picking.update(|p| *p = !*p)
                    button.ru-button.rf-mode(class:on = painted.get(), title = "Pick what's painted, pointer-events: none included") { "Painted" }
                        => painted.update(|p| *p = !*p)
                    button.ru-button.rf-mode(class:on = follow.get(), title = "Pick whatever the page's keyboard focus moves to") { "Focus" }
                        => follow.update(|f| *f = !*f)
                    button.ru-button.rf-mode(
                        class:on = widgets.get(),
                        class:none = !all.with(|a| a.iter().any(|l| !l.site.is_empty())),
                        title = "Show only the widgets the app's code built",
                    ) { "Widgets only" } => widgets.update(|w| *w = !*w)
                    button.ru-button.rf-count(
                        class:none = found.with(Vec::is_empty),
                        title = "Show the page's problems",
                    ) {
                        text("{}", found.with(|f| match f.len() {
                            1 => "1 problem".to_owned(),
                            n => format!("{n} problems"),
                        }))
                    } => layout.update(|l| _ = l.select(sections::PROBLEMS))
                }
                search("Filter by element or code line", filter)
                p.rf-hint(class:on = picking.get()) { "Point at the page; a click keeps it, Escape stops." }
            }
        }
        // Each section is built once, waiting here until the dock shows it.
        let holder = ui.element(panel, root, r#"<div class="rf-holder"></div>"#);
        let section = |ui: &mut Ui, panel: &mut Document, class: &'static str| -> NodeId {
            let n = ui.element(panel, holder, r#"<div class="rf-section"></div>"#);
            panel.set_class(n, class, true);
            n
        };
        let elements = section(&mut ui, panel, "rf-elements");
        ui! { &mut ui, panel, elements; [selected, lines, closed, all]
            div.rf-outline(navkeys = "app") {
                for line in lines by line.node {
                    div.rf-line(
                        style = format!("padding-left: {}px", 2 + 10 * u32::from(line.get().depth)),
                        class:on = selected.get() == Some(line.get().node),
                        class:dim = line.get().dim,
                    ) {
                        button.rf-arrow(class:open = line.get().open, class:leaf = !line.get().kids)
                            => closed.update(|c| toggle(c, line.peek().node))
                        button.rf-pick {
                            span.rf-name { text("{}", line.get().label) }
                            span.rf-src { text("{}", line.get().site) }
                        } => selected.set(Some(line.get().node))
                    }
                }
            }
            p.rf-empty(class:none = !all.with(Vec::is_empty)) { "The page has no elements yet." }
        }
        let properties = section(&mut ui, panel, "rf-properties");
        ui! { &mut ui, panel, properties; [shown, open_source, attrs, style, picked]
            div.rf-empty(class:none = picked.get()) {
                p.rf-empty-title { "Nothing picked" }
                p { "Press Pick and point at the page: what's under the pointer shows here, a click keeps it and Escape stops. A row of Elements picks its element too." }
            }
            div.rf-details(class:none = !picked.get()) {
                div.rf-title {
                    span.rf-selector { text("{}", shown.with(|d| d.selector.clone())) }
                    span.rf-size { text("{}", shown.with(|d| match d.rect {
                        Some(r) => format!("{} \u{d7} {} at {}, {}", px(r.w), px(r.h), px(r.x), px(r.y)),
                        None => "not drawn".to_owned(),
                    })) }
                }
                p.rf-text(class:none = shown.with(|d| d.text.is_empty())) { text("\u{201c}{}\u{201d}", shown.with(|d| d.text.clone())) }
                p.rf-state(class:none = shown.with(|d| d.state.is_empty())) {
                    text("{}", shown.with(|d| d.state.join(" \u{b7} ")))
                }
                button.rf-site(class:none = shown.with(|d| d.built.site.is_none())) {
                    text("{}", shown.with(built_line))
                } => open_source.set(shown.peek().built.site)
                p.rf-chain(class:none = shown.with(|d| d.built.chain.is_empty())) {
                    text("{}", shown.with(chain_line))
                }
                button.rf-site(class:none = shown.with(|d| markup_site(d).is_none())) {
                    text("{}", shown.with(|d| d.source.as_ref().map(|s| format!("Authored at {}:{}:{}", s.name, s.line, s.column)).unwrap_or_default()))
                } => open_source.set(markup_site(&shown.peek()))
                p.rf-chain(class:none = shown.with(|d| authored_line(d).is_empty())) { text("{}", shown.with(authored_line)) }
                pre.rf-props(class:none = shown.with(|d| d.source.as_ref().is_none_or(|s| s.excerpt.is_empty()))) {
                    text("{}", shown.with(|d| d.source.as_ref().map(|s| s.excerpt.clone()).unwrap_or_default()))
                }
                p.rf-heading { text("Attributes ({})", attrs.with(Vec::len)) }
                div.rf-table {
                    for row in attrs by row.name.clone() {
                        div.rf-row {
                            span.rf-key { text("{}", row.get().name) }
                            span.rf-value { text("{}", row.get().value) }
                        }
                    }
                }
                p.rf-heading { "Computed style" }
                div.rf-table {
                    for row in style by row.name.clone() {
                        div.rf-row {
                            span.rf-key { text("{}", row.get().name) }
                            span.rf-value { text("{}", row.get().value) }
                        }
                    }
                }
            }
        }
        let problems_section = section(&mut ui, panel, "rf-problems");
        ui! { &mut ui, panel, problems_section; [rows]
            div.rf-problems {
                div.rf-empty(class:none = !rows.with(Vec::is_empty)) {
                    p.rf-empty-title { "No problems" }
                    p { "The page's markup, styles and last frame raised nothing." }
                }
                for row in rows by row.index {
                    div.rf-problem(
                        class:error = row.get().severity == "error",
                        class:warning = row.get().severity == "warning",
                    ) {
                        span.rf-severity { text("{}", row.get().severity) }
                        span.rf-value { text("{}", row.get().text) }
                    }
                }
            }
        }
        {
            let (shown, attrs, style, picked) = (shown.clone(), attrs.clone(), style.clone(), picked.clone());
            ui.effect(panel, move |_| {
                let (has, a, s) = shown.with(|d| {
                    let a: Vec<Row> = d
                        .attrs
                        .iter()
                        .map(|(name, value)| Row {
                            name: name.clone(),
                            value: value.clone(),
                        })
                        .collect();
                    let s: Vec<Row> = d
                        .style
                        .iter()
                        .map(|(name, value)| Row {
                            name: (*name).to_owned(),
                            value: value.clone(),
                        })
                        .collect();
                    (!d.selector.is_empty(), a, s)
                });
                picked.set(has);
                attrs.set(a);
                style.set(s);
            });
            let (found, rows) = (found.clone(), rows.clone());
            ui.effect(panel, move |_| rows.set(found.with(|f| sections::problem_rows(f))));
        }
        {
            let (all, closed, filter, selected, lines, widgets) = (
                all.clone(),
                closed.clone(),
                filter.clone(),
                selected.clone(),
                lines.clone(),
                widgets.clone(),
            );
            ui.effect(panel, move |_| {
                let only = widgets.get();
                let shown = all.with(|a| {
                    closed.with(|c| {
                        filter.with(|f| match only {
                            true => tree::visible(&tree::widgets_only(a), c, f, selected.get()),
                            false => tree::visible(a, c, f, selected.get()),
                        })
                    })
                });
                lines.set(shown);
            });
        }
        if let Some(outline) = tree::outline(panel) {
            let (lines, closed, selected) = (lines.clone(), closed.clone(), selected.clone());
            ui.on(outline, move |doc, e| {
                let EventKind::Key { key, .. } = e.kind else {
                    return Reply::Unhandled;
                };
                let rows = lines.peek();
                match tree::key(&rows, selected.peek(), key) {
                    TreeMove::Focus(i) => {
                        selected.set(Some(rows[i].node));
                        if let Some((_, Some(button))) = tree::row(doc, i) {
                            doc.focus(e.user, Some(button), FocusFrom::Keyboard);
                        }
                    }
                    TreeMove::Open(i) | TreeMove::Close(i) => closed.update(|c| toggle(c, rows[i].node)),
                    TreeMove::Stay => return Reply::Unhandled,
                }
                Reply::Handled
            });
        }
        let events = section(&mut ui, panel, "rf-events");
        let trace = trace::TraceView::mount(&mut ui, panel, events, selected.clone());
        // The costly sections read the page only while they're shown.
        let open_of = |ui: &mut Ui, panel: &mut Document, name: &'static str| {
            let open = ui.var(sections::shown(&layout.peek(), name));
            let (l, o) = (layout.clone(), open.clone());
            ui.effect(panel, move |_| {
                let now = l.with(|l| sections::shown(l, name));
                if o.peek() != now {
                    o.set(now);
                }
            });
            open
        };
        let cascade_section = section(&mut ui, panel, "rf-cascade");
        let open = open_of(&mut ui, panel, sections::CASCADE);
        let cascade = cascade::CascadeView::mount(&mut ui, panel, cascade_section, selected.clone(), open);
        let motion_section = section(&mut ui, panel, "rf-motion");
        let open = open_of(&mut ui, panel, sections::MOTION);
        let motion = motion::MotionView::mount(&mut ui, panel, motion_section, selected.clone(), open);
        let draw_section = section(&mut ui, panel, "rf-draw");
        let open = open_of(&mut ui, panel, sections::DRAW);
        let frame = frame::FrameView::mount(&mut ui, panel, draw_section, selected.clone(), open);
        let cost_section = section(&mut ui, panel, "rf-cost");
        let open = open_of(&mut ui, panel, sections::COST);
        let cost = cost::CostView::mount(&mut ui, panel, cost_section, selected.clone(), open);
        let bodies = [
            (sections::ELEMENTS, elements),
            (sections::PROPERTIES, properties),
            (sections::CASCADE, cascade_section),
            (sections::EVENTS, events),
            (sections::MOTION, motion_section),
            (sections::DRAW, draw_section),
            (sections::COST, cost_section),
            (sections::PROBLEMS, problems_section),
        ];
        // The dock moves each section into its panel's body the first time it's docked.
        ui.dock(panel, root, &layout, move |_, doc, body, name| {
            if let Some(&(_, section)) = bodies.iter().find(|(n, _)| *n == name) {
                _ = doc.move_node(section, body, None);
            }
        });
        Ok(Reflector {
            ui,
            selected,
            picking,
            open_source,
            all,
            lines,
            closed,
            filter,
            widgets,
            painted,
            follow,
            followed: None,
            shown,
            found,
            trace,
            cascade,
            motion,
            frame,
            cost,
            root,
            layout,
            other: sections::layout(true),
            wide: false,
            cycled: 1,
        })
    }

    /// Takes the panel's input and brings it in step: once a frame, before the panel's update.
    pub fn update(&mut self, panel: &mut Document) -> usize {
        self.fit(panel);
        let n = self.ui.update(panel);
        if self.frame.step(panel) | self.cost.step() {
            n + self.ui.update(panel)
        } else {
            n
        }
    }

    /// Lays the sections out for the panel's width, as it was last drawn: side by side from
    /// [`sections::WIDE_FROM`] pixels, stacked below [`sections::NARROW_BELOW`]. Each width keeps the arrangement
    /// the developer made of it.
    fn fit(&mut self, panel: &Document) {
        let Some(w) = panel.element_rect(self.root).map(|r| r.w) else {
            return;
        };
        let wide = if self.wide {
            w >= sections::NARROW_BELOW
        } else {
            w >= sections::WIDE_FROM
        };
        if wide != self.wide {
            self.wide = wide;
            let before = self.layout.peek();
            self.layout.set(std::mem::replace(&mut self.other, before));
        }
    }

    /// Whether the sections are side by side, the panel being wide enough.
    pub fn is_wide(&self) -> bool {
        self.wide
    }

    /// Shows section `name` (`"Elements"`, `"Properties"`, `"Cascade"`, `"Events"`, `"Motion"`, `"Draw"`, `"Cost"`
    /// or `"Problems"`) in its stack: false if there's no such section.
    pub fn show_section(&mut self, name: &str) -> bool {
        let Some(i) = sections::ALL.iter().position(|&s| s == name) else {
            return false;
        };
        self.cycled = i;
        self.layout.update(|l| _ = l.select(name));
        true
    }

    /// Shows the next section after the one last shown this way (the one before it when `forward` is false), in
    /// the order the narrow layout's tabs list them: what Ctrl+Tab and Ctrl+Shift+Tab do in the inspector.
    pub fn next_section(&mut self, forward: bool) -> &'static str {
        let n = sections::ALL.len();
        self.cycled = if forward {
            (self.cycled + 1) % n
        } else {
            (self.cycled + n - 1) % n
        };
        let name = sections::ALL[self.cycled];
        self.layout.update(|l| _ = l.select(name));
        name
    }

    /// Whether the Frame section's Capture frame was pressed since this was last asked: the host then
    /// captures a frame of the page (`ruin::render::capture::FrameCapture`) and hands it to
    /// [`Reflector::show_capture`].
    pub fn take_capture_request(&mut self) -> bool {
        self.frame.take_request()
    }

    /// Shows a captured frame in the Frame section: its costs and why, its findings, its draws to play back,
    /// and the draws under the next picked pixel.
    pub fn show_capture(&mut self, capture: crate::render::capture::FrameCapture) {
        self.frame.show(capture);
    }

    /// The frame the Frame section shows, if one was captured.
    pub fn capture(&self) -> Option<&crate::render::capture::FrameCapture> {
        self.frame.capture()
    }

    /// Whether the Frame section is open.
    pub fn frame_open(&self) -> bool {
        self.frame.is_open()
    }

    /// Whether the host should count what each command of `page`'s live frame costs and hand it to
    /// [`Reflector::show_costs`] now: the Cost section's recorder is recording and hasn't had this frame, or the
    /// section is shown and it hasn't counted yet, Count again was pressed, or Live is on and a few updates went
    /// by. Call it once a frame, after the page's update; while the section is hidden and nothing is recorded
    /// it's false, and nothing is counted.
    pub fn costs_wanted(&mut self, page: &Document) -> bool {
        self.cost.wanted(page)
    }

    /// Takes what each element of `page`'s live frame costs, for the Cost section to show and its recorder to
    /// keep: `costs` are the renderer's for that frame ([`crate::render::RenderCore::costs`] by the renderer that
    /// drew it, `drawn`, or else [`crate::render::FrameCosts::of_list`]).
    pub fn show_costs(&mut self, page: &Document, costs: &crate::render::FrameCosts, drawn: bool) {
        let report = crate::render::FrameReport::of(page, costs, drawn, cost::ROWS);
        self.cost.take(page, report);
    }

    /// Adds what the renderer did with `page`'s update `frame` ([`crate::document::RenderNote`]), for a renderer on
    /// another thread, which says so after the panel took the frame in: the Cost section says why it was built
    /// again, and a capture of it what the renderer did. `note` is as [`Document::note_render_of`] returns it, with
    /// its element. Returns whether the panel shows something new.
    pub fn note_render(&mut self, page: &Document, frame: u64, note: crate::document::RenderNote) -> bool {
        let captured = self.frame.note_render(frame, note);
        self.cost.note_render(page, frame, note) || captured
    }

    /// Starts recording the page's frames (or stops), as the Cost section's Record button does: from then on
    /// [`Reflector::costs_wanted`] asks for each frame's costs, and the recorder keeps their reports.
    pub fn record_frames(&mut self, on: bool) {
        self.cost.set_recording(on);
    }

    /// Keeps the last `frames` frames recorded ([`crate::render::RECORDED_FRAMES`] until told).
    pub fn set_recorded_frames(&mut self, frames: usize) {
        self.cost.set_recorded_frames(frames);
    }

    /// Gives what the Draw and Cost sections' Save buttons save to the host, from [`Reflector::take_save`], rather
    /// than writing it to a file: for a host with no files, as in a browser. Off by default.
    pub fn set_saves_to_host(&mut self, on: bool) {
        self.frame.saves.set_to_host(on);
        self.cost.saves().set_to_host(on);
    }

    /// The oldest save the host hasn't had, when it keeps them ([`Reflector::set_saves_to_host`]).
    pub fn take_save(&mut self) -> Option<crate::render::SavedCapture> {
        self.frame.saves.take().or_else(|| self.cost.saves().take())
    }

    /// The Cost section's recorder, with the frames it recorded.
    pub fn recorder(&self) -> &crate::render::FrameRecorder {
        self.cost.recorder()
    }

    /// Shows recorded frame `at` (an index into [`crate::render::FrameRecorder::frames`]) in the Cost section,
    /// as stepping to it does, or the live frame again (`None`). It's shown at the panel's next update.
    pub fn show_recorded(&mut self, at: Option<usize>) {
        self.cost.show_recorded(at);
    }

    /// The recorded frame the Cost section shows, if it shows one: picks on the page find its elements
    /// ([`crate::render::FrameReport::element_at`]) and the highlight is where it drew them.
    pub fn recorded_frame(&self) -> Option<&crate::render::FrameReport> {
        self.cost.pinned()
    }

    /// Opens a recording (a saved `.ruincap`'s, [`crate::render::capture::CaptureFile`]) in the Cost section, to
    /// step through as if just recorded: it shows the first frame built again.
    pub fn show_recording(&mut self, recording: crate::render::Recording) {
        self.cost.open_recording(recording);
        self.show_section(sections::COST);
    }

    /// Shows `report` in the Cost section: the live frame's, or one kept from an earlier frame (a recorder's),
    /// which it names its elements and picks against by value.
    pub fn show_report(&mut self, page: &Document, report: crate::render::FrameReport) {
        self.cost.show(page, report);
    }

    /// The frame report the Cost section shows, if it has one.
    pub fn cost_report(&self) -> Option<&crate::render::FrameReport> {
        self.cost.report()
    }

    /// Reads the page again: its outline, the picked element's details and its problems. Call it after an update
    /// that changed the page, or after [`Reflector::update`] when the panel picked another element; the panel
    /// changes only where what it shows did.
    pub fn inspect(&mut self, page: &Document) {
        self.trace.reset_if_foreign(page);
        self.all.set(outline(page));
        self.follow_focus(page);
        let picked = self.selected.peek().filter(|&n| page.tree().element(n).is_some());
        if picked != self.selected.peek() {
            self.selected.set(picked);
        }
        self.shown.set(picked.map(|n| details(page, n)).unwrap_or_default());
        self.found.set(problems(page));
        self.trace.sync(page, true);
        self.cascade.sync(page, true);
        self.motion.sync(page, true);
        if self.cost.is_open() {
            self.cost.read_history(page);
        }
    }

    /// Start a bounded event history and clear selection. Reattach after replacing the inspected document.
    /// This does not enable or drain the application's event log; dropping the reflector stops capture.
    pub fn observe_events(&mut self, page: &mut Document) {
        self.trace.observe(page);
    }

    /// Refresh event history, cascade controls and live motion even when the page has no rendering damage.
    /// Call `update(panel)` afterwards when this returns true.
    pub fn refresh_events(&mut self, page: &Document) -> bool {
        if self.follow_focus(page) {
            self.shown
                .set(self.selected.peek().map(|n| details(page, n)).unwrap_or_default());
            return true;
        }
        let events = self.trace.sync(page, false);
        let cascade = self.cascade.sync(page, false);
        let motion = self.motion.sync(page, false);
        events || cascade || motion
    }

    /// Picks element `node` of the page (`None`: none).
    pub fn select(&mut self, node: Option<NodeId>) {
        self.selected.set(node);
        self.open_to(node);
    }

    /// Picks the element of the page at `(x, y)`, in page pixels, and stops pointing. Returns it.
    pub fn pick(&mut self, page: &Document, x: f32, y: f32) -> Option<NodeId> {
        // A recorded frame shown: what it drew there.
        let hit = self.cost.pick(page, x, y).unwrap_or_else(|| self.at(page, x, y));
        if hit.is_some() {
            self.selected.set(hit);
            self.open_to(hit);
        }
        self.picking.set(false);
        self.frame.pick(x, y);
        hit
    }

    /// While Pick is on, selects the element of the page at `(x, y)` (in page pixels) as the pointer moves, and
    /// keeps pointing: the outline and the details follow the pointer until a click keeps what's under it
    /// ([`Reflector::pick`]) or [`Reflector::stop_picking`]. Returns whether the selection changed.
    pub fn hover(&mut self, page: &Document, x: f32, y: f32) -> bool {
        if !self.picking.peek() {
            return false;
        }
        if let Some(hit) = self.cost.pick(page, x, y) {
            if hit.is_some() {
                self.selected.set(hit);
            }
            return true;
        }
        let hit = self.at(page, x, y);
        if hit.is_none() || hit == self.selected.peek() {
            return false;
        }
        self.selected.set(hit);
        self.open_to(hit);
        true
    }

    /// The code or markup line the developer clicked in the details since the host last asked: the host opens it
    /// in their editor, with [`open_in_editor`] or a way of its own.
    pub fn take_open_request(&mut self) -> Option<CodeSite> {
        let site = self.open_source.peek();
        if site.is_some() {
            self.open_source.set(None);
        }
        site
    }

    /// What a pick at `(x, y)` selects: the element that takes the pointer there or, with **Painted** on, the one
    /// drawn there; with the outline showing only widgets, the widget it is or is part of (itself when it's in
    /// none).
    fn at(&self, page: &Document, x: f32, y: f32) -> Option<NodeId> {
        let hit = if self.painted.peek() {
            page.painted_at(x, y)
        } else {
            page.hit_test(x, y)
        }?;
        if !self.widgets.peek() {
            return Some(hit);
        }
        Some(self.all.with(|all| tree::widget_of(all, hit)).unwrap_or(hit))
    }

    /// Shows only the widgets the app's code built in the outline (`true`), as its **Widgets only** button does,
    /// leaving out their parts and markup; a pick then selects the widget the element under the pointer is part
    /// of.
    pub fn set_widgets_only(&mut self, on: bool) {
        self.widgets.set(on);
    }

    /// Makes the selection follow the page's keyboard focus (`true`), as the panel's **Focus** button does: each
    /// time focus moves to an element, it's picked, so Tab and the arrow keys can be watched walking the page.
    /// A pick in between holds until focus moves again.
    pub fn set_follow_focus(&mut self, on: bool) {
        self.follow.set(on);
    }

    /// With **Focus** on, picks the page's focused element when focus has moved to it since it was last
    /// followed. Returns whether the selection changed.
    fn follow_focus(&mut self, page: &Document) -> bool {
        if !self.follow.peek() {
            self.followed = None;
            return false;
        }
        let focused = page.focused(User::FIRST);
        if self.followed == Some(focused) {
            return false;
        }
        self.followed = Some(focused);
        if focused.is_none() || focused == self.selected.peek() {
            return false;
        }
        self.selected.set(focused);
        self.open_to(focused);
        true
    }

    /// Picks what's painted (`true`), as the panel's **Painted** button does: elements with `pointer-events:
    /// none`, such as labels and overlays the pointer passes through, are picked too. Off, a pick finds what takes
    /// the pointer, as a click on the page would.
    pub fn set_pick_painted(&mut self, on: bool) {
        self.painted.set(on);
    }

    /// Opens the outline's rows that `node` is in, so its row shows.
    fn open_to(&mut self, node: Option<NodeId>) {
        let Some(node) = node else { return };
        let up = self.all.with(|all| tree::containers(all, node));
        if self.closed.with(|c| up.iter().any(|n| c.contains(n))) {
            self.closed.update(|c| up.iter().for_each(|n| _ = c.remove(n)));
        }
    }

    /// Closes the outline's row of element `node` (`open` false) or opens it, as its arrow does.
    pub fn set_open(&mut self, node: NodeId, open: bool) {
        if self.closed.with(|c| c.contains(&node)) == open {
            self.closed.update(|c| toggle(c, node));
        }
    }

    /// Shows only the outline's rows whose element or code line holds `text` (in any case), with the rows
    /// they're in; empty shows them all. The panel's filter box sets it too.
    pub fn set_filter(&mut self, text: &str) {
        self.filter.set(text.to_owned());
    }

    /// The outline's rows shown now: the whole [`outline`] less what's in closed rows or filtered out.
    pub fn rows(&self) -> Vec<Line> {
        self.lines.peek()
    }

    /// Starts pointing, as the panel's Pick button does.
    pub fn start_picking(&mut self) {
        self.picking.set(true);
    }

    /// Stops pointing, keeping what's picked: Escape while picking.
    pub fn stop_picking(&mut self) {
        self.picking.set(false);
    }

    /// Whether the panel's Pick button is on: the host gives the page's next click to [`Reflector::pick`] instead
    /// of the page, and the pointer's moves to [`Reflector::hover`].
    pub fn picking(&self) -> bool {
        self.picking.peek()
    }

    /// The picked element.
    pub fn selected(&self) -> Option<NodeId> {
        self.selected.peek()
    }

    /// Where the picked element is drawn on the page, for the host to outline: moved by the translates and
    /// transforms it's drawn through, as a window an app drags is.
    pub fn highlight(&self, page: &Document) -> Option<Rect> {
        if self.frame.is_open()
            && let Some(quad) = self.frame.highlight()
        {
            return Some(quad);
        }
        if let Some(rect) = self.cost.highlight(self.selected.peek()) {
            return Some(rect);
        }
        self.selected.peek().and_then(|n| page.drawn_rect(n))
    }

    /// The element whose outline row is under the pointer in panel document `panel`: the panel shows where it
    /// is on the page, as pointing at the page shows its row.
    pub fn pointed(&self, panel: &Document) -> Option<NodeId> {
        let hovered = panel.hovered(User::FIRST)?;
        let outline = tree::outline(panel)?;
        let t = panel.tree();
        let row = std::iter::once(hovered)
            .chain(t.ancestors(hovered))
            .find(|&n| t.get(n).and_then(|n| n.parent()) == Some(outline))?;
        let i = t
            .children(outline)
            .filter(|&c| t.element(c).is_some())
            .position(|c| c == row)?;
        self.lines.with(|lines| lines.get(i).map(|l| l.node))
    }

    /// Scrolls the outline of panel document `panel` to show the picked element's line. False when the line
    /// is there but not laid out yet, so it's worth asking again after the panel's next update.
    pub fn reveal(&self, panel: &mut Document) -> bool {
        let Some(picked) = self.selected.peek() else {
            return true;
        };
        let Some(i) = self.lines.with(|lines| lines.iter().position(|l| l.node == picked)) else {
            return true;
        };
        match tree::row(panel, i) {
            Some((row, _)) => panel.scroll_into_view(row).is_some(),
            None => true,
        }
    }
}

/// Takes `node` out of `set`, or puts it in when it wasn't.
fn toggle(set: &mut HashSet<NodeId>, node: NodeId) {
    if !set.remove(&node) {
        set.insert(node);
    }
}
