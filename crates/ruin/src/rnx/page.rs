//! The elements of the page as handlers and effects have them, in a `ref`'s `current` and an event's `target`: what they're
//! asked and told goes to the page at once.
//!
//! Code of Rune's gets no reference to the document, as Rune keeps what it's given for as long as it likes. So the page is
//! lent to it instead: while a handler runs, the document is in [`PAGE`], and a blank one is where it was.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use ruin::{Change, Document, Event, EventKind, FocusFrom, KeyOutcome, NodeId, Rect, SetError, User};
use rune::runtime::{InstAddress, Memory, Object, Output, Protocol, VmError, VmResult};
use rune::{Any, ContextError, Module, Value};

use super::hooks::Ref;
use super::markup::Site;
use super::tasks::Tasks;
use super::value::{text_of, type_name, value};

struct Page {
    doc: Box<Document>,
    /// Who did what the handler is about.
    user: User,
    tasks: Rc<Tasks>,
}

thread_local! {
    static PAGE: RefCell<Option<Page>> = const { RefCell::new(None) };
}

/// Lends a page to the code that runs.
#[derive(Default)]
pub(super) struct Lender {
    /// What's where the page was meanwhile.
    blank: Option<Box<Document>>,
}

/// Gives the page back, after a panic too.
struct GiveBack<'a> {
    doc: &'a mut Document,
    blank: &'a mut Option<Box<Document>>,
    /// The page of an app whose handler runs this one.
    outer: Option<Page>,
}

impl Lender {
    /// Runs `f`, in which the elements of `doc` can be asked and told things, as `user` does.
    /// What goes on after it is in `tasks`.
    pub fn lend<T>(&mut self, doc: &mut Document, user: User, tasks: Rc<Tasks>, f: impl FnOnce() -> T) -> T {
        let mut lent = self.blank.take().unwrap_or_else(|| Box::new(Document::new()));
        std::mem::swap(doc, &mut *lent);
        let outer = PAGE.replace(Some(Page { doc: lent, user, tasks }));
        let _back = GiveBack {
            doc,
            blank: &mut self.blank,
            outer,
        };
        f()
    }
}

impl Drop for GiveBack<'_> {
    fn drop(&mut self) {
        if let Some(mut page) = PAGE.replace(self.outer.take()) {
            std::mem::swap(self.doc, &mut *page.doc);
            *self.blank = Some(page.doc);
        }
    }
}

/// What goes on in the page whose code runs, and the time there.
pub(super) fn tasks() -> Option<(Rc<Tasks>, f64)> {
    PAGE.with_borrow(|page| page.as_ref().map(|p| (p.tasks.clone(), p.doc.time())))
}

/// Who did what the code that runs is about.
pub(super) fn user() -> User {
    PAGE.with_borrow(|page| page.as_ref().map_or(User::FIRST, |p| p.user))
}

/// What runs from here on is about what `user` did.
pub(super) fn act_as(user: User) {
    PAGE.with_borrow_mut(|page| {
        if let Some(page) = page {
            page.user = user;
        }
    });
}

/// An element in the page.
#[derive(Any, Clone, Copy, PartialEq)]
#[rune(item = ::ruin, name = Node)]
pub(super) struct InPage(pub NodeId);

/// What an element is given as `ref`.
#[derive(Clone)]
pub(super) enum Refers {
    To(Ref),
    /// Called with the element once it's in the page. What that returns is called when it leaves.
    Calls(Value),
}

/// A `ref` of an element that's in the page.
pub(super) struct Attached {
    pub site: Arc<Site>,
    pub node: NodeId,
    pub refers: Refers,
    /// What to call when it leaves.
    pub end: Option<Value>,
}

impl Attached {
    pub fn is_same(&self, other: &Attached) -> bool {
        self.node == other.node
            && match (&self.refers, &other.refers) {
                (Refers::To(a), Refers::To(b)) => a.is_same(b),
                // A function that's written in the markup is another each time.
                (Refers::Calls(_), Refers::Calls(_)) => true,
                _ => false,
            }
    }

    /// Takes the element out of its ref, unless that has something else by now.
    pub fn clear(&self) {
        if let Refers::To(r) = &self.refers
            && element(&r.get()) == Some(self.node)
        {
            r.set(value(()));
        }
    }
}

/// The element that `of` is.
pub(super) fn element(of: &Value) -> Option<NodeId> {
    of.borrow_ref::<InPage>().ok().map(|e| e.0)
}

/// An element with the page it's in.
struct Here<'a> {
    doc: &'a mut Document,
    user: User,
    node: NodeId,
}

fn here<T>(node: NodeId, f: impl FnOnce(Here<'_>) -> Result<T, VmError>) -> Result<T, VmError> {
    PAGE.with_borrow_mut(|page| {
        let Some(Page { doc, user, .. }) = page else {
            return Err(VmError::panic(
                "an element is asked and told things in a handler or an effect, and not while the page is built",
            ));
        };
        if doc.tree().get(node).is_none() {
            return Err(VmError::panic("this element isn't in the page any more"));
        }
        let user = *user;
        f(Here { doc, user, node })
    })
}

type Answer = Result<Value, VmError>;

impl Here<'_> {
    fn tag(&self) -> String {
        format!("`<{}>`", self.doc.tag_name(self.node).unwrap_or("?"))
    }

    /// Whether it changed anything, or that this isn't for this element.
    fn told(&self, change: Change, not_taken: &str, invalid: &str) -> Answer {
        let why = match change {
            Change::Failed(SetError::Gone) => "isn't in the page any more",
            Change::Failed(SetError::NotTaken) => not_taken,
            Change::Failed(_) => invalid,
            change => return Ok(value(change.changed())),
        };
        Err(VmError::panic(format!("this {} {why}", self.tag())))
    }

    /// Whether it has the focus now. What can't have it at the moment, as it's disabled or hidden, doesn't get it. What never
    /// can is a mistake.
    fn focus(&mut self) -> Answer {
        let change = self.doc.focus(self.user, Some(self.node), FocusFrom::Script);
        let never = change == Change::Failed(SetError::NotTaken)
            && self.doc.attr(self.node, "tabindex").is_none()
            && !matches!(
                self.doc.tag_name(self.node),
                Some("a" | "button" | "input" | "select" | "textarea" | "summary")
            )
            && !self.doc.tag_name(self.node).is_some_and(|t| t.contains('-'));
        if never {
            let tag = self.tag();
            return Err(VmError::panic(format!(
                "a {tag} can't have the focus: give it a `tabindex`, which is `-1` for one that Tab passes by"
            )));
        }
        Ok(value(self.doc.focused(self.user) == Some(self.node)))
    }

    /// Its text from byte `from` to byte `to` is selected, and it has the focus.
    fn select(&mut self, from: usize, to: usize) -> Answer {
        if !self.doc.is_text_field(self.node) {
            return Err(VmError::panic(format!("this {} isn't a text field", self.tag())));
        }
        self.focus()?;
        Ok(value(
            self.doc.editing(self.user) == Some(self.node) && {
                self.doc.select(self.user, from, to);
                true
            },
        ))
    }

    /// Where it's drawn in the page, and nowhere while it's hidden.
    fn rect(&mut self) -> Rect {
        self.doc.lay_out_now();
        self.doc.drawn_rect(self.node).unwrap_or_default()
    }

    /// The size of what's inside its border, and of everything that scrolls in there.
    fn inside(&mut self) -> [f32; 4] {
        self.doc.lay_out_now();
        let frame = self.doc.current();
        let inside = frame.and_then(|f| f.layout.box_of(self.node)).map(|b| b.padding_box());
        let Rect { w, h, .. } = inside.unwrap_or_default();
        let (x, y) = self.doc.scroll_range(self.node).unwrap_or_default();
        [w, h, w + x, h + y]
    }

    fn scroll_to(&mut self, x: f32, y: f32) -> Answer {
        self.doc.lay_out_now();
        let change = self.doc.scroll_to(self.node, (x, y));
        self.told(
            change,
            "doesn't scroll: give it an `overflow: auto`",
            "can't scroll there",
        )
    }

    fn open_dialog(&mut self, modal: bool) -> Answer {
        let change = if modal {
            self.doc.show_modal(self.user, self.node)
        } else {
            self.doc.show_dialog(self.user, self.node)
        };
        let otherwise = if modal {
            "is open in the page already, and not over it: close it first"
        } else {
            "is open over the page already: close it first"
        };
        self.told(change, "isn't a `<dialog>`", otherwise)
    }

    fn open_popover(&mut self) -> Answer {
        let change = self.doc.show_popover(self.user, self.node, None);
        self.told(
            change,
            "has no `popover` attribute",
            "is open as a dialog: close it first",
        )
    }

    /// As it's shown now: a dialog, a popover, a dropdown, or a `<details>`.
    fn is_open(&self) -> bool {
        self.doc.attr(self.node, "open").is_some()
            || self.doc.is_popover_open(self.node)
            || self.doc.is_open(self.node) == Some(true)
    }
}

/// What a method takes, for its message.
fn given<const N: usize>(args: &[Value], takes: &str) -> Result<[f32; N], VmError> {
    let numbers = args.iter().map(|v| match v.as_integer::<i64>() {
        Ok(n) => Some(n as f32),
        Err(_) => v.as_float().ok().map(|n| n as f32),
    });
    let numbers: Option<Vec<f32>> = numbers.collect();
    numbers
        .and_then(|n| n.try_into().ok())
        .ok_or_else(|| VmError::panic(format!("it takes {takes}")))
}

/// A text that may be left out.
fn text_given(args: &[Value]) -> Result<Option<String>, VmError> {
    match args {
        [] => Ok(None),
        [one] if one.into_unit().is_ok() => Ok(None),
        [one] => text_of(one)
            .map(Some)
            .ok_or_else(|| VmError::panic(format!("it takes a text, and not {}", type_name(one)))),
        _ => Err(VmError::panic("it takes one text, or nothing")),
    }
}

fn number(n: f32) -> Value {
    value(f64::from(n))
}

fn as_object(rect: Rect) -> Value {
    let mut out = Object::new();
    for (name, n) in [
        ("x", rect.x),
        ("y", rect.y),
        ("width", rect.w),
        ("height", rect.h),
        ("left", rect.x),
        ("top", rect.y),
        ("right", rect.x + rect.w),
        ("bottom", rect.y + rect.h),
    ] {
        let name = name.try_into().expect("there's memory for a name");
        out.insert(name, number(n)).expect("there's memory for a number");
    }
    value(out)
}

type Method = fn(Here<'_>, &[Value]) -> Answer;

/// What an element can be told, each with whether it did something. Those of the web's have its names, as Rune writes them.
const METHODS: [(&str, Method); 20] = [
    ("focus", |mut e, _| e.focus()),
    ("blur", |e, _| {
        let has = e.doc.focused(e.user) == Some(e.node);
        Ok(value(has && e.doc.focus(e.user, None, FocusFrom::Script).changed()))
    }),
    ("click", |e, _| {
        let event = match e.doc.activate(e.user, e.node) {
            KeyOutcome::Activated(n) => (n, EventKind::Activated),
            KeyOutcome::Edited(n) => (n, EventKind::Edited),
            KeyOutcome::Submitted(n) => (n, EventKind::Submitted),
            KeyOutcome::Ignored => (e.node, EventKind::Activated),
            _ => return Ok(value(())),
        };
        e.doc.emit_event(Event::new(e.user, event.0, event.1));
        Ok(value(()))
    }),
    // `select` is a word of Rune's own.
    ("select_all", |mut e, _| e.select(0, usize::MAX)),
    ("select_range", |mut e, args| {
        let [from, to] = given(args, "where the selection begins and ends, in bytes")?;
        e.select(from as usize, to as usize)
    }),
    ("rect", |mut e, _| Ok(as_object(e.rect()))),
    ("scroll_into_view", |e, _| {
        e.doc.lay_out_now();
        e.doc.scroll_into_view(e.node);
        Ok(value(()))
    }),
    ("scroll_to", |mut e, args| {
        let [x, y] = given(args, "how far to the right and how far down, as two numbers")?;
        e.scroll_to(x, y)
    }),
    ("scroll_by", |mut e, args| {
        let [dx, dy] = given(args, "how much further to the right and down, as two numbers")?;
        let (x, y) = e.doc.scroll_offset(e.node);
        e.scroll_to(x + dx, y + dy)
    }),
    ("show_modal", |mut e, _| e.open_dialog(true)),
    ("show", |mut e, _| e.open_dialog(false)),
    ("close", |e, args| {
        let said = text_given(args)?;
        let change = e.doc.close_dialog(e.user, e.node, said.as_deref());
        e.told(change, "isn't a `<dialog>`", "can't be closed")
    }),
    ("show_popover", |mut e, _| e.open_popover()),
    ("hide_popover", |e, _| {
        let change = e.doc.hide_popover(e.user, e.node);
        e.told(change, "has no `popover` attribute", "can't be hidden")
    }),
    ("toggle_popover", |mut e, _| {
        if e.doc.is_popover_open(e.node) {
            e.doc.hide_popover(e.user, e.node);
        } else {
            e.open_popover()?;
        }
        Ok(value(e.doc.is_popover_open(e.node)))
    }),
    ("restart_animations", |e, _| Ok(value(e.doc.restart_animations(e.node)))),
    ("contains", |e, args| {
        let [other] = args else {
            return Err(VmError::panic("it takes another element"));
        };
        // What an event or a ref doesn't have isn't in it either.
        let other = match element(other) {
            Some(other) => other,
            None if other.into_unit().is_ok() => return Ok(value(false)),
            None => {
                let what = type_name(other);
                return Err(VmError::panic(format!("it takes another element, and not {what}")));
            }
        };
        Ok(value(
            e.doc.tree().get(other).is_some() && e.doc.tree().is_inside(other, e.node),
        ))
    }),
    ("attr", |e, args| {
        let name = text_given(args)?.ok_or_else(|| VmError::panic("it takes an attribute's name"))?;
        Ok(e.doc
            .attr(e.node, &name)
            .map_or_else(|| value(()), |v| value(v.to_owned())))
    }),
    ("set_style", |e, args| {
        let [name, to] = args else {
            return Err(VmError::panic(
                "it takes a property and its value, or `()` to take it away",
            ));
        };
        let (name, to) = (
            text_given(std::slice::from_ref(name))?,
            text_given(std::slice::from_ref(to))?,
        );
        match e.doc.set_style(e.node, &name.unwrap_or_default(), to.as_deref()) {
            Change::Failed(why) => Err(VmError::panic(why.to_string())),
            change => Ok(value(change.changed())),
        }
    }),
    ("emit", |e, args| {
        let (name, detail) = match args {
            [name] => (text_of(name), Some(String::new())),
            [name, detail] => (text_of(name), text_of(detail)),
            _ => (None, None),
        };
        let (Some(name), Some(detail)) = (name, detail) else {
            return Err(VmError::panic(
                "it takes the event's name, and a text that goes with it",
            ));
        };
        if !e.doc.emit(e.user, e.node, &name, &detail) {
            return Err(VmError::panic(format!(
                "an event of an app's own has a `-` in its name, as `row-picked`, and no spaces: not `{name}`"
            )));
        }
        Ok(value(()))
    }),
];

type Field = fn(Here<'_>) -> Value;

const FIELDS: [(&str, Field); 17] = [
    ("id", |e| value(e.doc.id(e.node).unwrap_or_default().to_owned())),
    ("tag", |e| value(e.doc.tag_name(e.node).unwrap_or_default().to_owned())),
    ("text", |e| value(e.doc.text_content(e.node))),
    ("value", |e| {
        e.doc.value(e.node).map_or_else(|| value(()), |v| value(v.to_owned()))
    }),
    ("checked", |e| e.doc.checked(e.node).map_or_else(|| value(()), value)),
    ("is_valid", |e| e.doc.is_valid(e.node).map_or_else(|| value(()), value)),
    ("is_open", |e| value(e.is_open())),
    ("is_focused", |e| value(e.doc.focused(e.user) == Some(e.node))),
    ("return_value", |e| value(e.doc.dialog_return_value(e.node).to_owned())),
    ("scroll_left", |e| number(e.doc.scroll_offset(e.node).0)),
    ("scroll_top", |e| number(e.doc.scroll_offset(e.node).1)),
    ("client_width", |mut e| number(e.inside()[0])),
    ("client_height", |mut e| number(e.inside()[1])),
    ("scroll_width", |mut e| number(e.inside()[2])),
    ("scroll_height", |mut e| number(e.inside()[3])),
    ("selection_start", |e| {
        selection(&e).map_or_else(|| value(()), |r| value(r.start))
    }),
    ("selection_end", |e| {
        selection(&e).map_or_else(|| value(()), |r| value(r.end))
    }),
];

/// The bytes of its text that are selected, while it's the field that's edited.
fn selection(e: &Here<'_>) -> Option<std::ops::Range<usize>> {
    let selection = e.doc.selection(e.user)?;
    (selection.field == e.node).then(|| selection.range())
}

pub(super) fn install(m: &mut Module) -> Result<(), ContextError> {
    m.ty::<InPage>()?;
    for (name, method) in METHODS {
        let call = move |memory: &mut dyn Memory, at: InstAddress, count: usize, out: Output| -> VmResult<()> {
            let args = rune::vm_try!(memory.slice_at(at, count)).to_vec();
            let result = match args.split_first() {
                Some((of, args)) => match element(of) {
                    Some(node) => here(node, |e| method(e, args)).map_err(|e| with_name(name, e)),
                    None => Err(VmError::panic(format!("`{name}` is for an element"))),
                },
                None => Err(VmError::panic(format!("`{name}` is for an element"))),
            };
            let result = rune::vm_try!(result);
            rune::vm_try!(out.store(memory, result));
            VmResult::Ok(())
        };
        m.raw_function(name, call).build_associated::<InPage>()?;
    }
    for (name, field) in FIELDS {
        m.field_function(&Protocol::GET, name, move |of: &InPage| -> VmResult<Value> {
            answer(here(of.0, |e| Ok(field(e))))
        })?;
    }
    m.field_function(&Protocol::SET, "value", |of: &InPage, to: Value| {
        done(here(of.0, |e| {
            let text = text_of(&to).ok_or_else(|| {
                VmError::panic(format!(
                    "a control's `value` is a text or a number, and not {}",
                    type_name(&to)
                ))
            })?;
            let change = e.doc.set_value(e.node, &text);
            e.told(change, "has no `value` of its own", "can't have this value")
        }))
    })?;
    m.field_function(&Protocol::SET, "checked", |of: &InPage, to: bool| {
        done(here(of.0, |e| {
            let change = e.doc.set_checked(e.node, to);
            e.told(change, "isn't a checkbox or a radio button", "can't be checked")
        }))
    })?;
    m.field_function(&Protocol::SET, "scroll_left", |of: &InPage, to: Value| {
        done(here(of.0, |mut e| {
            let [to] = given(&[to], "a number")?;
            let y = e.doc.scroll_offset(e.node).1;
            e.scroll_to(to, y)
        }))
    })?;
    m.field_function(&Protocol::SET, "scroll_top", |of: &InPage, to: Value| {
        done(here(of.0, |mut e| {
            let [to] = given(&[to], "a number")?;
            let x = e.doc.scroll_offset(e.node).0;
            e.scroll_to(x, to)
        }))
    })?;
    m.associated_function("is_in_page", |of: &InPage| {
        PAGE.with_borrow(|page| page.as_ref().is_some_and(|p| p.doc.tree().get(of.0).is_some()))
    })?;
    m.associated_function(&Protocol::PARTIAL_EQ, |a: &InPage, b: Value| element(&b) == Some(a.0))?;
    m.associated_function(&Protocol::EQ, |a: &InPage, b: &InPage| a == b)?;
    Ok(())
}

/// What a method says of what it's given begins with its name.
fn with_name(name: &str, e: VmError) -> VmError {
    let said = e.to_string();
    let said = said.strip_prefix("Panicked: ").unwrap_or(&said);
    match said.strip_prefix("it takes ") {
        Some(takes) => VmError::panic(format!("`{name}` takes {takes}")),
        None => e,
    }
}

fn answer(of: Answer) -> VmResult<Value> {
    match of {
        Ok(v) => VmResult::Ok(v),
        Err(e) => VmResult::Err(e),
    }
}

fn done(of: Answer) -> VmResult<()> {
    match of {
        Ok(_) => VmResult::Ok(()),
        Err(e) => VmResult::Err(e),
    }
}
