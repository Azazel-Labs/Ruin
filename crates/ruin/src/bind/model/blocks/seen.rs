//! What a part of the page was made of when it was last worked out. While all of it is the same, the part is passed over,
//! so a change to one record of a list works out that record's row and no other.
//!
//! A value of the program's is known by its stamp. What's read of a list's record is compared, as a write to the list says
//! nothing of which record it was.
use super::live::{Fragment, Live, place};
use super::*;

/// What a part reads of the records it's in, found once from its markup.
pub(super) struct Watch {
    items: Vec<Watched>,
    /// A front end fills a slot in it, which has to be put in its place each time.
    moves: bool,
}

/// What looks through a part's markup for it.
#[derive(Default)]
struct Search {
    /// Each with its place, as a part can show the same thing, or many things, many times.
    items: HashMap<Watched, usize>,
    moves: bool,
}

#[derive(PartialEq, Eq, Hash)]
struct Watched {
    /// How many loops out from the part its record is.
    depth: usize,
    what: What,
}

#[derive(PartialEq, Eq, Hash)]
enum What {
    Index,
    Shown(Option<Box<str>>, bool),
    /// With a list or a record whole, as a function is given it.
    Whole(Option<Box<str>>),
}

#[derive(PartialEq)]
enum Saw {
    Index(usize),
    Shown(Option<Value>),
    Whole(Option<Data>),
}

pub(super) struct Seen {
    /// The values that were read, each with its stamp.
    vars: Vec<(u32, u64)>,
    items: Vec<Saw>,
    /// See [`Item::written`].
    written: u64,
    controls: Vec<(Control, Option<Value>)>,
    /// How many times a name of the model had been given a source.
    given: u64,
    /// The required fields that weren't there, which are told of for as long as they aren't.
    missing: Vec<(NodeId, String)>,
}

/// What someone can change too, so that it can hold something else than it was given: what was typed, when nothing took
/// it. A write to the list it's in sets that back, as a write to a value does.
#[derive(Clone, Copy)]
pub(in super::super) enum Control {
    Value(NodeId),
    Checked(NodeId),
    /// A `<details>` or a dialog.
    Open(NodeId),
}

impl Control {
    pub(super) fn of(op: &Op, node: NodeId) -> Option<Control> {
        match op {
            Op::Value(_) => Some(Control::Value(node)),
            Op::Checked(_) => Some(Control::Checked(node)),
            Op::Attr(name, _) if &**name == "open" => Some(Control::Open(node)),
            _ => None,
        }
    }

    fn held(self, doc: &Document) -> Option<Value> {
        match self {
            Control::Value(node) => held(doc, node, false),
            Control::Checked(node) => held(doc, node, true),
            Control::Open(node) => doc.attr(node, "open").map(Value::from),
        }
    }
}

impl Watch {
    /// For a row of `repeat`.
    pub fn row(repeat: &Repeat) -> Watch {
        Search::of(|s| s.parts(&repeat.body, 0))
    }

    /// For all of `repeat`.
    pub fn rows(repeat: &Repeat) -> Watch {
        Search::of(|s| s.repeat(repeat, 0))
    }

    /// For what's in an element, and its attributes.
    pub fn inside(spec: &Blueprint) -> Watch {
        Search::of(|s| s.node(spec, 0))
    }
}

impl Search {
    fn of(look: impl FnOnce(&mut Search)) -> Watch {
        let mut search = Search::default();
        look(&mut search);
        let mut items: Vec<_> = search.items.into_iter().collect();
        items.sort_unstable_by_key(|i| i.1);
        Watch {
            items: items.into_iter().map(|i| i.0).collect(),
            moves: search.moves,
        }
    }

    /// `within` is how many loops of the part's own `parts` are in.
    fn parts(&mut self, parts: &[Part], within: usize) {
        for part in parts {
            match part {
                Part::Node(spec) => self.node(spec, within),
                Part::Project(_) => self.moves = true,
                Part::Slot { body, .. } => self.parts(body, within),
                Part::If(arms) => {
                    for (test, body) in arms {
                        test.iter().for_each(|e| self.expr(e, within, false));
                        self.parts(body, within);
                    }
                }
                Part::For(repeat) => self.repeat(repeat, within),
            }
        }
    }

    fn repeat(&mut self, repeat: &Repeat, within: usize) {
        repeat.field.iter().for_each(|e| self.expr(e, within, true));
        repeat.key.iter().for_each(|e| self.expr(e, within + 1, false));
        self.parts(&repeat.body, within + 1);
        self.parts(&repeat.empty, within);
    }

    fn node(&mut self, spec: &Blueprint, within: usize) {
        for op in &spec.ops {
            match op {
                Op::Text(segs) | Op::Interpolated(_, segs) => {
                    for s in segs {
                        if let Seg::Expr(e) = s {
                            self.expr(e, within, false);
                        }
                    }
                }
                Op::Attr(_, e) | Op::Class(_, e) | Op::Value(e) | Op::Checked(e) => self.expr(e, within, false),
                Op::Style(style) => self.expr(&style.value, within, false),
                // Worked out when the event comes.
                Op::On(_) => {}
            }
        }
        self.parts(&spec.children, within);
    }

    fn expr(&mut self, e: &Expr, within: usize, whole: bool) {
        expr::walk(e, &mut |e| match e {
            Expr::App { args, .. } | Expr::Call(expr::Func::Json, args) | Expr::List(args) => {
                args.iter().for_each(|a| self.expr(a, within, true))
            }
            Expr::Object(fields) => fields.iter().for_each(|(_, e)| self.expr(e, within, true)),
            Expr::Name(name, field) => {
                let (depth, index) = match name.place.get() {
                    Place::Item(depth) => (depth, false),
                    Place::Index(depth) => (depth, true),
                    _ => return,
                };
                let Some(depth) = depth.checked_sub(within) else { return };
                let field = field.as_deref().map(Into::into);
                let what = match (index, whole) {
                    (true, _) => What::Index,
                    (_, true) => What::Whole(field),
                    _ => What::Shown(field, name.required_field.get()),
                };
                let place = self.items.len();
                self.items.entry(Watched { depth, what }).or_insert(place);
            }
            _ => {}
        });
    }
}

impl Watch {
    /// Whether what `seen` was made of is all as it was. If so, whoever is reading now reads it too.
    pub fn is_as(&self, seen: Option<&Seen>, doc: &Document, env: &Env<'_>) -> bool {
        let Some(seen) = seen else { return false };
        let same = |(w, saw): (&Watched, &Saw)| {
            let Some(row) = env.row(w.depth) else { return false };
            match (&w.what, saw) {
                (_, Saw::Index(i)) => *i == row.index,
                (What::Shown(field, required), Saw::Shown(v)) => {
                    row.list.is_item(row.index, field.as_deref(), *required, v.as_ref())
                }
                (What::Whole(field), Saw::Whole(d)) => row.list.is_data(row.index, field.as_deref(), d.as_ref()),
                _ => false,
            }
        };
        let held = |(control, was): &(Control, Option<Value>)| control.held(doc) == *was;
        let same = (seen.written == written(env) || seen.controls.iter().all(held))
            && seen.given == env.shared.names.borrow().given()
            && self.items.iter().zip(&seen.items).all(same)
            && env.shared.added.runtime().read_again(&seen.vars);
        if same {
            if !seen.missing.is_empty() {
                let mut missing = env.shared.missing_fields.borrow_mut();
                missing.extend(seen.missing.iter().cloned());
            }
            env.shared.saw_controls(seen.controls.iter().map(|c| c.0));
        }
        same
    }

    /// Runs `update`, and returns what it was made of, when that's enough to pass the part over next time.
    pub fn see(&self, doc: &mut Document, env: &Env<'_>, update: impl FnOnce(&mut Document)) -> Option<Box<Seen>> {
        if self.moves {
            update(doc);
            return None;
        }
        let saw = |w: &Watched| {
            let row = env.row(w.depth)?;
            Some(match &w.what {
                What::Index => Saw::Index(row.index),
                What::Shown(field, required) => Saw::Shown(row.list.item(row.index, field.as_deref(), *required)),
                What::Whole(field) => Saw::Whole(row.list.data(row.index, field.as_deref())),
            })
        };
        let (shared, rt) = (env.shared, env.shared.added.runtime());
        let items = self.items.iter().map(saw).collect::<Option<Vec<_>>>();
        let outer = shared.missing_fields.take();
        let outer_controls = shared.controls.replace(Some(Vec::new()));
        let writes = rt.changes();
        let ((), vars) = rt.capture(|| update(doc));
        let controls = shared.controls.replace(outer_controls).unwrap_or_default();
        shared.saw_controls(controls.iter().copied());
        let missing = shared.missing_fields.replace(outer);
        let missing: Vec<_> = missing.into_iter().collect();
        shared.missing_fields.borrow_mut().extend(missing.iter().cloned());
        // A function that writes a value may have read it first.
        if rt.changes() != writes {
            return None;
        }
        Some(Box::new(Seen {
            vars,
            items: items?,
            written: written(env),
            controls: controls.into_iter().map(|c| (c, c.held(doc))).collect(),
            given: shared.names.borrow().given(),
            missing,
        }))
    }
}

fn written(env: &Env<'_>) -> u64 {
    env.item.as_ref().map_or(0, |i| i.written)
}

impl Shared {
    /// Has the part that's being worked out know of `controls` in it.
    pub(super) fn saw_controls(&self, controls: impl IntoIterator<Item = Control>) {
        if let Some(saw) = &mut *self.controls.borrow_mut() {
            saw.extend(controls);
        }
    }
}

impl Fragment {
    /// Forgets what everything here was made of, as other bindings are to follow it.
    pub(super) fn forget(&mut self) {
        self.seen = None;
        for part in &mut self.parts {
            match part {
                Live::Node(_, body, _) | Live::Arm(_, body) => body.forget(),
                Live::Rows(rows) => {
                    rows.seen = None;
                    rows.contents_mut().for_each(Fragment::forget);
                }
                Live::Project(..) | Live::Empty => {}
            }
        }
    }

    /// Keeps what's here in its place, after `after`, as the update that's passed over would have.
    pub(super) fn place(&self, doc: &mut Document, parent: NodeId, after: &mut Option<NodeId>) {
        for part in &self.parts {
            match part {
                Live::Node(n, ..) => place(doc, *n, parent, after),
                Live::Arm(_, body) => body.place(doc, parent, after),
                Live::Rows(rows) => rows.contents().for_each(|c| c.place(doc, parent, after)),
                Live::Project(..) | Live::Empty => {}
            }
        }
    }
}
