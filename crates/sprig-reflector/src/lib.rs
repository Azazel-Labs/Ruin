//! Sprig's inspector: what's in a page, where each element is drawn, its attributes and computed style, and what's
//! wrong with the page, as data and as a panel built with Sprig's own widgets.
//!
//! The functions read a page: [`outline`] its elements, [`details`] one element, [`problems`] its diagnostics.
//! [`Reflector`] shows them in a separate document: its widgets never enter the inspected page's tree. It shows
//! the outline, the picked element's details and the page's problems. Optional event observation keeps an
//! independent bounded history without consuming the application's event log.
//!
//! ```
//! use sprig_document::{Document, Viewport};
//! use sprig_reflector::Reflector;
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

use std::fmt::Write as _;

use sprig_document::{Document, EditError, NodeId, Rect};
use sprig_widgets::{Ui, Var, ui};

mod input;
pub use input::{InspectorInput, InspectorOverlay, InspectorRoute};

mod panel;
pub use panel::{InspectorPanel, PanelPlace};

mod cascade;
mod css;
mod motion;
mod trace;

mod source;
pub use source::{BuiltBy, SourceLocation, built_by, full_site, short_site, source_location, tidy_path};

#[cfg(test)]
mod tests;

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
            });
        }
        let below = if tree.element(n).is_some() { depth + 1 } else { depth };
        let kids: Vec<NodeId> = tree.children(n).collect();
        stack.extend(kids.into_iter().rev().map(|k| (k, below)));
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
    let style = page
        .current()
        .and_then(|f| f.styles.get(node))
        .map(|s| {
            vec![
                ("display", css::keyword(&s.display)),
                ("position", css::keyword(&s.position)),
                ("width", css::size(&s.width)),
                ("height", css::size(&s.height)),
                ("margin", css::sides(&s.margin, css::length_auto)),
                ("padding", css::sides(&s.padding, css::length)),
                ("border-width", css::sides(&css::border_widths(s), css::length)),
                ("flex-direction", css::keyword(&s.flex_direction)),
                (
                    "gap",
                    format!("{} {}", css::length(&s.row_gap), css::length(&s.column_gap)),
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
    Details {
        selector: page.selector(node),
        source: source_location(page, node),
        built: built_by(page, node),
        rect: page.element_rect(node),
        attrs,
        style,
        text: clip(text.trim(), TEXT_SHOWN),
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

/// The containers around it: `In section.sp-window (main.rs:40:5) › div.sp-app (main.rs:38:5)`.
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

/// An inspector panel, built with Sprig's widgets in a document of its own, showing a page: its outline, the
/// picked element's details, and its problems.
#[derive(Debug)]
pub struct Reflector {
    ui: Ui,
    selected: Var<Option<NodeId>>,
    picking: Var<bool>,
    lines: Var<Vec<Line>>,
    shown: Var<Details>,
    found: Var<Vec<String>>,
    trace: trace::TraceView,
    cascade: cascade::CascadeView,
    motion: motion::MotionView,
}

impl Reflector {
    /// Builds the panel into element `root` of document `panel`, adding its styles.
    pub fn mount(panel: &mut Document, root: NodeId) -> Result<Reflector, EditError> {
        let mut ui = Ui::mount(panel, root)?;
        panel.set_stylesheet("sprig-reflector", STYLE);
        let selected = ui.var(None::<NodeId>);
        let picking = ui.var(false);
        let lines = ui.var(Vec::<Line>::new());
        let shown = ui.var(Details::default());
        let found = ui.var(Vec::<String>::new());
        let open = ui.var(true);
        ui! { &mut ui, panel, root; [selected, picking, lines, shown, found, open]
            div.rf-bar {
                button("Pick") => picking.update(|p| *p = !*p)
                span.rf-hint(class:on = picking.get()) { "point at the page; click keeps it, Esc stops" }
            }
            div.rf-outline {
                for line in lines by line.node {
                    button.rf-line(
                        style = format!("padding-left: {}px", 4 + 12 * u32::from(line.get().depth)),
                        class:on = selected.get() == Some(line.get().node),
                    ) {
                        span.rf-name { text("{}", line.get().label) }
                        span.rf-src { text("{}", line.get().site) }
                    } => selected.set(Some(line.get().node))
                }
            }
            div.rf-details {
                text("{}", shown.with(|d| d.selector.clone()))
                text("{}", shown.with(|d| match d.rect {
                    Some(r) => format!("{} \u{d7} {} at {}, {}", px(r.w), px(r.h), px(r.x), px(r.y)),
                    None => "not drawn".to_owned(),
                }))
                text("{}", shown.with(|d| d.text.clone()))
                p.rf-site(class:none = shown.with(|d| d.built.site.is_none())) {
                    text("{}", shown.with(built_line))
                }
                p.rf-chain(class:none = shown.with(|d| d.built.chain.is_empty())) {
                    text("{}", shown.with(chain_line))
                }
                text("{}", shown.with(|d| match &d.source {
                    Some(s) => format!("Authored at {}:{}:{}", s.name, s.line, s.column),
                    None if d.selector.is_empty() || d.built.site.is_some() => String::new(),
                    None => "No markup source (created at runtime)".to_owned(),
                }))
                pre.rf-props { text("{}", shown.with(|d| d.source.as_ref().map(|s| s.excerpt.clone()).unwrap_or_default())) }
                collapse("Attributes and style", open) {
                    pre.rf-props {
                        text("{}", shown.with(|d| {
                            let mut out = String::new();
                            for (k, v) in &d.attrs {
                                _ = writeln!(out, "[{k}] {v}");
                            }
                            for (k, v) in &d.style {
                                _ = writeln!(out, "{k}: {v}");
                            }
                            out
                        }))
                    }
                }
            }
            div.rf-problems {
                text("{}", found.with(|f| match f.len() {
                    0 => "No problems".to_owned(),
                    1 => "1 problem".to_owned(),
                    n => format!("{n} problems"),
                }))
                pre.rf-props { text("{}", found.with(|f| f.join("\n"))) }
            }
        }
        let trace = trace::TraceView::mount(&mut ui, panel, root, selected.clone());
        let cascade = cascade::CascadeView::mount(&mut ui, panel, root, selected.clone());
        let motion = motion::MotionView::mount(&mut ui, panel, root, selected.clone());
        Ok(Reflector {
            ui,
            selected,
            picking,
            lines,
            shown,
            found,
            trace,
            cascade,
            motion,
        })
    }

    /// Takes the panel's input and brings it in step: once a frame, before the panel's update.
    pub fn update(&mut self, panel: &mut Document) -> usize {
        self.ui.update(panel)
    }

    /// Reads the page again: its outline, the picked element's details and its problems. Call it after an update
    /// that changed the page, or after [`Reflector::update`] when the panel picked another element; the panel
    /// changes only where what it shows did.
    pub fn inspect(&mut self, page: &Document) {
        self.trace.reset_if_foreign(page);
        self.lines.set(outline(page));
        let picked = self.selected.peek().filter(|&n| page.tree().element(n).is_some());
        if picked != self.selected.peek() {
            self.selected.set(picked);
        }
        self.shown.set(picked.map(|n| details(page, n)).unwrap_or_default());
        self.found.set(problems(page));
        self.trace.sync(page, true);
        self.cascade.sync(page, true);
        self.motion.sync(page, true);
    }

    /// Start a bounded event history and clear selection. Reattach after replacing the inspected document.
    /// This does not enable or drain the application's event log; dropping the reflector stops capture.
    pub fn observe_events(&mut self, page: &mut Document) {
        self.trace.observe(page);
    }

    /// Refresh event history, cascade controls and live motion even when the page has no rendering damage.
    /// Call `update(panel)` afterwards when this returns true.
    pub fn refresh_events(&mut self, page: &Document) -> bool {
        let events = self.trace.sync(page, false);
        let cascade = self.cascade.sync(page, false);
        let motion = self.motion.sync(page, false);
        events || cascade || motion
    }

    /// Picks element `node` of the page (`None`: none).
    pub fn select(&mut self, node: Option<NodeId>) {
        self.selected.set(node);
    }

    /// Picks the element of the page at `(x, y)`, in page pixels, and stops pointing. Returns it.
    pub fn pick(&mut self, page: &Document, x: f32, y: f32) -> Option<NodeId> {
        let hit = page.hit_test(x, y);
        if hit.is_some() {
            self.selected.set(hit);
        }
        self.picking.set(false);
        hit
    }

    /// While Pick is on, selects the element of the page at `(x, y)` (in page pixels) as the pointer moves, and
    /// keeps pointing: the outline and the details follow the pointer until a click keeps what's under it
    /// ([`Reflector::pick`]) or [`Reflector::stop_picking`]. Returns whether the selection changed.
    pub fn hover(&mut self, page: &Document, x: f32, y: f32) -> bool {
        if !self.picking.peek() {
            return false;
        }
        let hit = page.hit_test(x, y);
        if hit.is_none() || hit == self.selected.peek() {
            return false;
        }
        self.selected.set(hit);
        true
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

    /// Where the picked element is drawn on the page, for the host to outline.
    pub fn highlight(&self, page: &Document) -> Option<Rect> {
        self.selected.peek().and_then(|n| page.element_rect(n))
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
        let Some(class) = panel.atoms().get("rf-outline") else {
            return true;
        };
        let tree = panel.tree();
        let row = tree
            .descendants(tree.root())
            .find(|&n| tree.element(n).is_some_and(|e| e.has_class(class)))
            .and_then(|outline| tree.children(outline).filter(|&c| tree.element(c).is_some()).nth(i));
        match row {
            Some(row) => panel.scroll_into_view(row).is_some(),
            None => true,
        }
    }
}
