//! The notebook: type LaTeX in a cell and it's typeset under it as you type, then worked out, with a slider for each
//! letter left to choose. A formula of `x` is plotted as a curve, one of `x` and `y` as a surface, `r = …` round a
//! circle.
//!
//! Ruin sets the math itself, as a browser does: `notebook_latex.rs` turns the LaTeX into MathML with the `katex-rs`
//! crate, and the cell puts that `<math>` in the page. The same reading of the LaTeX goes to `notebook_math.rs`, which
//! finds what the formula means, and `notebook_plot.rs` draws it. The page's own cells are its `section`s, which say
//! in attributes what LaTeX they open with and where their sliders are.

use std::collections::BTreeMap;

use ruin::{Document, EventCursor, EventKind, FocusFrom, NodeId, User};

#[path = "notebook_latex.rs"]
mod latex;
#[path = "notebook_math.rs"]
pub(crate) mod math;
#[path = "notebook_plot.rs"]
mod plot;

pub(crate) use latex::typeset;
use math::{Formula, Kind, understand, written};
use plot::{Flat, Line, Solid, View};

/// Degrees a surface turns per pixel dragged.
const DRAG_TURN: f32 = 0.4;
/// What a press of a zoom button shows, of what was shown.
const ZOOM: f64 = 1.5;

/// What fills a cell's `section`.
const CELL: &str = r#"<div class="in"><span class="count"></span><input class="source" aria-label="LaTeX" placeholder="LaTeX, such as \frac{1}{1 + x^2}" maxlength="400"><button class="remove" aria-label="Remove this cell">×</button></div>
<div class="set"></div>
<p class="note"></p>
<div class="params"></div>
<div class="stage"></div>"#;

/// The first element in `node` with the class `class`.
fn part(doc: &Document, node: NodeId, class: &str) -> Option<NodeId> {
    let named = |&n: &NodeId| {
        let classes = doc.attr(n, "class").unwrap_or("");
        classes.split_ascii_whitespace().any(|c| c == class)
    };
    doc.tree().descendants(node).find(named)
}

/// Puts `html` in `node` in place of what's there.
fn fill(doc: &mut Document, node: NodeId, html: &str) -> Vec<NodeId> {
    let old: Vec<NodeId> = doc.tree().children(node).collect();
    for n in old {
        // Its own children: never stale, never the root.
        let _ = doc.remove(n);
    }
    doc.insert_html(node, None, html).unwrap_or_default()
}

/// Makes `text` what `node` says, whether or not it said anything before.
fn say(doc: &mut Document, node: NodeId, text: &str) {
    if !doc.set_text(node, text).changed() && !text.is_empty() && doc.tree().children(node).next().is_none() {
        let _ = doc.create_text(node, None, text);
    }
}

/// The MathML for one name, such as `θ` or `x_0`.
fn letter(name: &str) -> String {
    match name.split_once('_') {
        Some((base, sub)) => format!("<math><msub><mi>{base}</mi><mi>{sub}</mi></msub></math>"),
        None => format!("<math><mi>{name}</mi></math>"),
    }
}

/// Where a slider for `name` runs, its step, and where it starts.
fn slider(name: &str) -> (f64, f64, f64, f64) {
    match name {
        // Letters that count things.
        "n" | "m" | "N" | "M" => (0.0, 12.0, 1.0, 3.0),
        _ => (-5.0, 5.0, 0.05, 1.0),
    }
}

/// `a=1, b=-2.5` as names and numbers.
fn settings(text: &str) -> BTreeMap<String, f64> {
    let pair = |p: &str| {
        let (name, v) = p.split_once('=')?;
        Some((name.trim().to_string(), v.trim().parse().ok()?))
    };
    text.split(',').filter_map(pair).collect()
}

/// One slider's row.
struct Row {
    name: String,
    place: usize,
    input: NodeId,
    value: NodeId,
}

enum Stage {
    Empty,
    Flat(Flat),
    Solid(Solid),
}

struct Cell {
    node: NodeId,
    source: NodeId,
    set: NodeId,
    note: NodeId,
    params: NodeId,
    stage: NodeId,
    formula: Option<Formula>,
    rows: Vec<Row>,
    /// Where each slider was left, by name, so a letter taken out and typed again comes back as it was.
    values: BTreeMap<String, f64>,
    plot: Stage,
    /// The width its plots open with.
    home: [f64; 2],
    view: View,
    /// Whether the value or the plot has to be worked out again.
    stale: bool,
}

impl Cell {
    /// Fills in the `section` `node` and typesets what its attributes give it.
    fn new(doc: &mut Document, node: NodeId) -> Option<Cell> {
        let latex = doc.attr(node, "data-latex").unwrap_or("").to_string();
        let values = settings(doc.attr(node, "data-values").unwrap_or(""));
        let reach = doc.attr(node, "data-reach").and_then(|r| r.parse().ok()).unwrap_or(6.0);
        fill(doc, node, CELL);
        let find = |class| part(doc, node, class);
        let mut cell = Cell {
            node,
            source: find("source")?,
            set: find("set")?,
            note: find("note")?,
            params: find("params")?,
            stage: find("stage")?,
            formula: None,
            rows: Vec::new(),
            values,
            plot: Stage::Empty,
            home: [-reach, reach],
            view: View::new([-reach, reach]),
            stale: false,
        };
        doc.set_value(cell.source, &latex);
        cell.retype(doc);
        Some(cell)
    }

    /// Typesets and reads what's in the field.
    fn retype(&mut self, doc: &mut Document) {
        let latex = doc.value(self.source).unwrap_or("").to_string();
        let (mathml, nodes) = match typeset(&latex) {
            Ok(done) => done,
            Err(wrong) => {
                // Halfway through a command, most likely: what was set stays, dimmed, until it reads again.
                doc.set_class(self.node, "broken", true);
                say(doc, self.note, &wrong);
                return;
            }
        };
        doc.set_class(self.node, "broken", false);
        fill(doc, self.set, &mathml);
        self.formula = None;
        let mut note = String::new();
        match understand(&nodes) {
            Ok(f) if too_slow(&f) => note = "Set, not plotted: it takes too long to work out at every point.".into(),
            Ok(f) => self.formula = Some(f),
            Err(why) => note = why,
        }
        say(doc, self.note, &note);
        self.view = View::new(self.home);
        self.stale = true;
        self.lay_params(doc);
        self.lay_stage(doc);
    }

    /// A slider for each letter the formula leaves to choose. The ones already there stay, to not pull a slider
    /// from under a hand or a letter out of the row it was in.
    fn lay_params(&mut self, doc: &mut Document) {
        let params = self.formula.as_ref().map_or(&[][..], |f| &f.params);
        let same = params.len() == self.rows.len() && params.iter().zip(&self.rows).all(|(p, r)| p.0 == r.name);
        if same {
            for (row, (_, place)) in self.rows.iter_mut().zip(params) {
                row.place = *place;
            }
            return;
        }
        fill(doc, self.params, "");
        self.rows.clear();
        for (name, place) in params {
            let (from, to, step, start) = slider(name);
            let start = *self.values.entry(name.clone()).or_insert(start);
            // One the page set past the usual end gets a longer slider.
            let (from, to) = (from.min(start), to.max(start));
            let html = format!(
                r#"<label class="param">{}<input type="range" aria-label="{name}" min="{from}" max="{to}" step="{step}" value="{start}"><span class="value">{}</span></label>"#,
                letter(name),
                written(start)
            );
            let Some(&row) = doc
                .insert_html(self.params, None, &html)
                .ok()
                .as_deref()
                .and_then(<[_]>::first)
            else {
                continue;
            };
            let input = doc.atoms().get("input");
            let input = doc
                .tree()
                .children(row)
                .find(|&n| doc.tree().element(n).is_some_and(|e| Some(e.tag) == input));
            if let (Some(input), Some(value)) = (input, part(doc, row, "value")) {
                self.rows.push(Row {
                    name: name.clone(),
                    place: *place,
                    input,
                    value,
                });
            }
        }
    }

    /// The box the formula is plotted in, of the kind it needs.
    fn lay_stage(&mut self, doc: &mut Document) {
        let kind = self.formula.as_ref().map(|f| &f.kind);
        let keeps = match kind {
            Some(Kind::Curve { .. } | Kind::Polar { .. }) => matches!(self.plot, Stage::Flat(_)),
            Some(Kind::Surface { .. }) => matches!(self.plot, Stage::Solid(_)),
            _ => matches!(self.plot, Stage::Empty),
        };
        if keeps {
            return;
        }
        let html = match kind {
            Some(Kind::Curve { .. } | Kind::Polar { .. }) => plot::FLAT,
            Some(Kind::Surface { .. }) => plot::SOLID,
            _ => "",
        };
        fill(doc, self.stage, html);
        let flat = part(doc, self.stage, "flat").and_then(|n| Flat::new(doc, n));
        let solid = part(doc, self.stage, "solid").map(Solid::new);
        self.plot = match (flat, solid) {
            (Some(f), _) => Stage::Flat(f),
            (_, Some(s)) => Stage::Solid(s),
            _ => Stage::Empty,
        };
    }

    /// The plot's own box.
    fn plot_node(&self) -> Option<NodeId> {
        match &self.plot {
            Stage::Empty => None,
            Stage::Flat(f) => Some(f.node),
            Stage::Solid(s) => Some(s.node),
        }
    }

    /// Works out the value or the plot again, if anything it depends on changed.
    fn work(&mut self, doc: &mut Document) {
        let resized = matches!(&self.plot, Stage::Flat(f) if f.resized(doc));
        if !self.stale && !resized {
            return;
        }
        self.stale = false;
        let Some(formula) = &self.formula else { return };
        let mut values = vec![0.0; formula.places];
        for row in &self.rows {
            values[row.place] = self.values.get(&row.name).copied().unwrap_or(1.0);
        }
        match (&formula.kind, &mut self.plot) {
            (Kind::Value(e), _) => {
                let v = e.value(&mut values);
                let text = if v.is_nan() {
                    "It has no value here.".to_string()
                } else {
                    format!("= {}", written(v))
                };
                say(doc, self.note, &text);
            }
            (Kind::Check(left, right), _) => {
                let (a, b) = (left.value(&mut values), right.value(&mut values));
                let text = if a.is_nan() || b.is_nan() {
                    "One side has no value here.".to_string()
                } else if a == b || (a - b).abs() <= 1e-6 * a.abs().max(b.abs()).max(1.0) {
                    format!("True: both sides are {}.", written(a))
                } else {
                    format!("False: the left side is {}, the right side {}.", written(a), written(b))
                };
                say(doc, self.note, &text);
            }
            (Kind::Curve { name, x, y }, Stage::Flat(flat)) => {
                flat.draw(doc, &Line::Along(*x, y), &mut values, &mut self.view);
                label(doc, flat.node, &format!("A curve plotted against {name}"));
            }
            (Kind::Polar { angle, r }, Stage::Flat(flat)) => {
                flat.draw(doc, &Line::Round(*angle, r), &mut values, &mut self.view);
                label(doc, flat.node, "A curve plotted round a circle");
            }
            (Kind::Surface { x, y, z }, Stage::Solid(solid)) => {
                solid.measure([*x, *y], z, &mut values, &mut self.view);
                solid.draw(doc);
                label(doc, solid.node, "A surface plotted over x and y");
            }
            _ => {}
        }
    }
}

/// Names a plot for screen readers: its `<svg>` or its 3D box, whichever has the role.
fn label(doc: &mut Document, plot: NodeId, text: &str) {
    let picture = doc
        .tree()
        .descendants(plot)
        .find(|&n| doc.attr(n, "role") == Some("img"));
    if let Some(n) = picture
        && doc.attr(n, "aria-label") != Some(text)
    {
        doc.set_attr(n, "aria-label", Some(text));
    }
}

fn too_slow(f: &Formula) -> bool {
    match &f.kind {
        Kind::Value(e) => !plot::quick(e, false),
        Kind::Check(a, b) => !plot::quick(a, false) || !plot::quick(b, false),
        Kind::Curve { y, .. } => !plot::quick(y, false),
        Kind::Polar { r, .. } => !plot::quick(r, false),
        Kind::Surface { z, .. } => !plot::quick(z, true),
    }
}

/// A drag across a plot: whose, where it's got to, and in which cell.
struct Drag {
    user: User,
    cell: usize,
    x: f32,
    y: f32,
}

pub struct NotebookDemo {
    cells: Vec<Cell>,
    add: Option<NodeId>,
    events: EventCursor,
    /// How many cells there have been, which numbers the next.
    count: usize,
    drag: Option<Drag>,
}

impl NotebookDemo {
    pub fn new(doc: &mut Document) -> NotebookDemo {
        doc.set_event_log(true);
        let mut demo = NotebookDemo {
            cells: Vec::new(),
            add: doc.element_by_id("add"),
            events: EventCursor::default(),
            count: 0,
            drag: None,
        };
        let written = doc.element_by_id("book").map(|book| {
            let all = doc.tree().descendants(book);
            all.filter(|&n| doc.attr(n, "data-latex").is_some()).collect::<Vec<_>>()
        });
        for node in written.unwrap_or_default() {
            demo.open(doc, node, usize::MAX);
        }
        demo
    }

    /// Makes the `section` `node` a cell, the `at`th or the last.
    fn open(&mut self, doc: &mut Document, node: NodeId, at: usize) {
        let Some(cell) = Cell::new(doc, node) else { return };
        self.count += 1;
        if let Some(n) = part(doc, node, "count") {
            say(doc, n, &format!("In [{}]", self.count));
        }
        let at = at.min(self.cells.len());
        self.cells.insert(at, cell);
        self.drag = None;
    }

    /// A new cell after the one at `after`, or at the end, with the caret in it.
    fn add(&mut self, doc: &mut Document, user: User, after: Option<usize>) {
        let Some(add) = self.add else { return };
        let Some(book) = doc.element_by_id("book") else { return };
        // Before whatever comes after that cell's section, or before the button.
        let before = after.map(|i| self.cells[i].node).and_then(|node| {
            let mut rest = doc.tree().children(book).skip_while(|&n| n != node);
            rest.nth(1)
        });
        let html = r#"<section class="cell" data-latex=""></section>"#;
        let made = doc.insert_html(book, before.or(Some(add)), html);
        if let Some(&node) = made.ok().as_deref().and_then(<[_]>::first) {
            let at = after.map_or(usize::MAX, |i| i + 1);
            self.open(doc, node, at);
            if let Some(cell) = self.cells.iter().find(|c| c.node == node) {
                doc.focus(user, Some(cell.source), FocusFrom::Script);
            }
        }
    }

    fn input(&mut self, doc: &mut Document) {
        for e in self.events.read(doc).to_vec() {
            let cell = self.cells.iter().position(|c| doc.tree().is_inside(e.node, c.node));
            match e.kind {
                EventKind::Edited => {
                    let Some(cell) = cell.map(|i| &mut self.cells[i]) else {
                        continue;
                    };
                    if e.node == cell.source {
                        cell.retype(doc);
                    } else if let Some(row) = cell.rows.iter().find(|r| r.input == e.node)
                        && let Some(v) = doc.value(row.input).and_then(|v| v.parse::<f64>().ok())
                    {
                        cell.values.insert(row.name.clone(), v);
                        say(doc, row.value, &written(v));
                        cell.stale = true;
                    }
                }
                EventKind::Submitted => {
                    if let Some(i) = cell.filter(|&i| self.cells[i].source == e.node) {
                        self.add(doc, e.user, Some(i));
                    }
                }
                EventKind::Activated if Some(e.node) == self.add => self.add(doc, e.user, None),
                EventKind::Activated => {
                    if let Some(i) = cell {
                        self.press(doc, i, e.node);
                    }
                }
                EventKind::Press { x, y } => {
                    let on = cell.filter(|&i| self.cells[i].plot_node() == Some(e.node));
                    if let Some(cell) = on {
                        self.drag = Some(Drag {
                            user: e.user,
                            cell,
                            x,
                            y,
                        });
                    }
                }
                EventKind::Drag { x, y } => self.dragged(doc, e.user, x, y),
                EventKind::Release if self.drag.as_ref().is_some_and(|d| d.user == e.user) => self.drag = None,
                _ => {}
            }
        }
    }

    /// One of the `i`th cell's buttons: remove it, or zoom its plot.
    fn press(&mut self, doc: &mut Document, i: usize, button: NodeId) {
        let cell = &mut self.cells[i];
        match doc.attr(button, "class") {
            Some("remove") => {
                let _ = doc.remove(cell.node);
                self.cells.remove(i);
                self.drag = None;
                return;
            }
            Some("in") => cell.view.zoom(1.0 / ZOOM),
            Some("out") => cell.view.zoom(ZOOM),
            Some("home") => {
                cell.view = View::new(cell.home);
                if let Stage::Solid(s) = &mut cell.plot {
                    (s.yaw, s.pitch) = plot::TURN;
                }
            }
            _ => return,
        }
        if matches!(cell.plot, Stage::Solid(_)) {
            // More of the floor is another sheet: its heights are fitted again.
            cell.view.fitted = false;
        }
        cell.stale = true;
    }

    /// Moves what a drag has hold of: a curve's plane goes with the hand, and a surface turns.
    fn dragged(&mut self, doc: &mut Document, user: User, x: f32, y: f32) {
        let Some(drag) = self.drag.as_mut().filter(|d| d.user == user) else {
            return;
        };
        let (dx, dy) = (x - drag.x, y - drag.y);
        (drag.x, drag.y) = (x, y);
        let cell = &mut self.cells[drag.cell];
        match &mut cell.plot {
            Stage::Flat(f) => {
                if let Some(r) = doc.element_rect(f.node).filter(|r| r.w > 0.0 && r.h > 0.0) {
                    cell.view.pan(f64::from(-dx / r.w), f64::from(dy / r.h));
                    cell.stale = true;
                }
            }
            Stage::Solid(s) => {
                s.yaw -= dx * DRAG_TURN;
                s.pitch = (s.pitch + dy * DRAG_TURN).clamp(-10.0, 85.0);
                // Only turned: the sheet is as it was.
                s.draw(doc);
            }
            Stage::Empty => {}
        }
    }
}

impl crate::samples::App for NotebookDemo {
    fn frame(&mut self, doc: &mut Document, _time: f64) {
        self.input(doc);
        let over = doc.hovered(User::FIRST);
        let pointer = doc.pointer(User::FIRST);
        for cell in &mut self.cells {
            cell.work(doc);
            if let Stage::Flat(flat) = &cell.plot {
                let on = over.is_some_and(|n| doc.tree().is_inside(n, flat.node)) && self.drag.is_none();
                let at = pointer.filter(|_| on).and_then(|p| doc.point_in(flat.node, p.x, p.y));
                flat.read(doc, at);
            }
        }
    }
}
