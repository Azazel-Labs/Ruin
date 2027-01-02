//! What the player did, as the handlers of an element hear it: always as one object, whose fields are those of the web's
//! events. A handler may leave it out.

use std::cell::Cell;
use std::rc::Rc;

use ruin::document::{AnimationEventKind, Key, TransitionEventKind};
use ruin::{Document, Event, EventKind, Modifiers, NodeId, User};
use rune::runtime::{Protocol, VmResult};
use rune::{Any, ContextError, Module, Value};

use super::page::InPage;
use super::value::value;

/// The events of Ruin's own. `on:name` is for those an HTML component or the app gives a name.
pub(super) const NAMES: [&str; 36] = [
    "onclick",
    "ondblclick",
    "oninput",
    "onchange",
    "onsubmit",
    "onfocus",
    "onblur",
    "onkeydown",
    "onkeyup",
    "onpointerdown",
    "onpointermove",
    "onpointerup",
    "onpointerenter",
    "onpointerleave",
    "oncontextmenu",
    "onwheel",
    "ongesture",
    "onscroll",
    "onresize",
    "ondragstart",
    "ondragenter",
    "ondragleave",
    "ondrop",
    "ondragend",
    "ontoggle",
    "oncancel",
    "onclose",
    "onanimationstart",
    "onanimationiteration",
    "onanimationend",
    "onanimationcancel",
    "ontransitionrun",
    "ontransitionstart",
    "ontransitionend",
    "ontransitioncancel",
    "onnavblocked",
];

/// Those that only the element they happen to hears.
const ALONE: [&str; 7] = [
    "onpointerenter",
    "onpointerleave",
    "onscroll",
    "onresize",
    "ontoggle",
    "oncancel",
    "onclose",
];

/// What people know from the web, and what it is here.
const WEBS: [(&str, &str); 15] = [
    ("onmouseenter", "onpointerenter"),
    ("onmouseover", "onpointerenter"),
    ("onmouseleave", "onpointerleave"),
    ("onmouseout", "onpointerleave"),
    ("onmousedown", "onpointerdown"),
    ("onmouseup", "onpointerup"),
    ("onmousemove", "onpointermove"),
    ("ontouchstart", "onpointerdown"),
    ("ontouchmove", "onpointermove"),
    ("ontouchend", "onpointerup"),
    ("onkeypress", "onkeydown"),
    ("ondoubleclick", "ondblclick"),
    ("onfocusin", "onfocus"),
    ("onfocusout", "onblur"),
    ("ondragover", "ondragenter"),
];

/// Whether what's given as `name` is called, and isn't an attribute.
pub(super) fn is_handler(name: &str) -> bool {
    name.starts_with("on:") || name.starts_with("bind:") || NAMES.contains(&name)
}

/// What to write for `name`, which is no handler.
pub(super) fn instead(name: &str) -> String {
    let lower = name.to_lowercase();
    if NAMES.contains(&lower.as_str()) {
        return format!("it's `{lower}`, as HTML has it");
    }
    if let Some((_, ours)) = WEBS.iter().find(|(webs, _)| *webs == lower) {
        let why = match lower.contains("mouse") || lower.contains("touch") {
            true => ", for a mouse, a finger and a pen alike",
            false => "",
        };
        return format!("it's `{ours}`{why}");
    }
    match ruin::dom::diag::suggest(&lower, NAMES) {
        Some(close) => format!("did you mean `{close}`?"),
        None => format!("a handler is one of {}", NAMES.join(", ")),
    }
}

/// Whether the elements around the one that `name` happens to hear of it, and so does a `use_event`, or why not.
pub(super) fn goes_around(name: &str) -> Result<(), String> {
    if ALONE.contains(&name) {
        return Err(format!("only the element itself hears `{name}`, so `use_event` can't"));
    }
    if NAMES.contains(&name) || name.strip_prefix("on:").is_some_and(|n| !n.is_empty()) {
        return Ok(());
    }
    Err(format!("there's no `{name}`: {}", instead(name)))
}

/// The object that a handler is given. What the event doesn't have is `()`.
#[derive(Any, Clone)]
#[rune(item = ::ruin, name = Event)]
pub(super) struct Happening(Rc<Inner>);

struct Inner {
    name: String,
    fields: Fields,
    mods: Modifiers,
    stopped: Cell<bool>,
    /// The element whose handler runs, of those it goes by on its way up.
    at: Cell<Option<NodeId>>,
}

/// An event on its way up from `node`.
pub(super) struct Sent {
    pub user: User,
    pub node: NodeId,
    pub name: String,
    pub happening: Happening,
    /// Whether the elements around it hear of it too.
    pub bubbles: bool,
}

/// What it may have: `event.value` and so on.
const FIELDS: [&str; 23] = [
    "target",
    "related_target",
    "value",
    "checked",
    "data",
    "submitter",
    "x",
    "y",
    "dx",
    "dy",
    "count",
    "scale",
    "rotation",
    "width",
    "height",
    "key",
    "code",
    "repeat",
    "open",
    "dropped",
    "detail",
    "animation",
    "property",
];

pub(super) type Fields = Vec<(&'static str, Value)>;

impl Sent {
    /// An event that `user` had at `node`, with `fields` and its `target`.
    pub fn new(user: User, node: NodeId, name: &str, mut fields: Fields, mods: Modifiers) -> Sent {
        fields.push(("target", value(InPage(node))));
        Sent {
            user,
            node,
            name: name.to_owned(),
            happening: Happening::new(name, fields, mods),
            bubbles: !ALONE.contains(&name),
        }
    }
}

impl Happening {
    pub fn new(name: &str, fields: Fields, mods: Modifiers) -> Happening {
        Happening(Rc::new(Inner {
            name: name.to_owned(),
            fields,
            mods,
            stopped: Cell::new(false),
            at: Cell::new(None),
        }))
    }

    pub fn is_stopped(&self) -> bool {
        self.0.stopped.get()
    }

    /// The element whose handler is next, or none for a `use_event`.
    pub fn is_at(&self, node: Option<NodeId>) {
        self.0.at.set(node);
    }

    fn field(&self, name: &str) -> Value {
        let found = self.0.fields.iter().find(|(n, _)| *n == name);
        found.map_or_else(|| value(()), |(_, v)| v.clone())
    }
}

/// A point on the page.
pub(super) fn at(x: f32, y: f32) -> Fields {
    vec![("x", number(x)), ("y", number(y))]
}

pub(super) fn number(n: f32) -> Value {
    value(f64::from(n))
}

/// `event` as a handler hears it, or `None` for one that none can ask for. What takes knowing what came before it is in
/// `ui/hear.rs`.
pub(super) fn of(doc: &Document, event: &Event) -> Option<Sent> {
    let (name, fields) = match &event.kind {
        EventKind::DragStart => ("ondragstart", vec![]),
        EventKind::DragEnter => ("ondragenter", vec![]),
        EventKind::DragLeave => ("ondragleave", vec![]),
        EventKind::Drop { x, y } => ("ondrop", at(*x, *y)),
        EventKind::DragEnd { dropped } => ("ondragend", vec![("dropped", value(*dropped))]),
        EventKind::ContextMenu { x, y, .. } => ("oncontextmenu", at(*x, *y)),
        EventKind::Wheel { x, y, dx, dy } => {
            let mut fields = at(*x, *y);
            fields.extend([("dx", number(*dx)), ("dy", number(*dy))]);
            ("onwheel", fields)
        }
        EventKind::Gesture(g) => {
            let mut fields = at(g.x, g.y);
            fields.extend([("dx", number(g.pan.0)), ("dy", number(g.pan.1))]);
            fields.extend([("scale", number(g.scale)), ("rotation", number(g.rotation))]);
            ("ongesture", fields)
        }
        EventKind::NavBlocked { toward } => ("onnavblocked", vec![("key", text(key_name(*toward)))]),
        EventKind::Toggle { open } => ("ontoggle", vec![("open", value(*open))]),
        EventKind::Cancel => ("oncancel", vec![]),
        EventKind::Close => ("onclose", vec![("value", text(doc.dialog_return_value(event.node)))]),
        EventKind::Custom { name, detail } => {
            let (name, fields) = (format!("on:{name}"), vec![("detail", text(detail))]);
            return Some(Sent::new(event.user, event.node, &name, fields, event.mods));
        }
        _ => return None,
    };
    Some(Sent::new(event.user, event.node, name, fields, event.mods))
}

/// The animations and transitions that got somewhere in the page's last update.
pub(super) fn of_motion(doc: &Document) -> Vec<Sent> {
    let sent = |node, name: &str, what, which: &str| {
        Sent::new(User::FIRST, node, name, vec![(what, text(which))], Modifiers::NONE)
    };
    let animations = doc.animation_events().iter().filter_map(|e| {
        let name = match e.kind {
            AnimationEventKind::Start => "onanimationstart",
            AnimationEventKind::Iteration => "onanimationiteration",
            AnimationEventKind::End => "onanimationend",
            AnimationEventKind::Cancel => "onanimationcancel",
            #[allow(unreachable_patterns)]
            _ => return None,
        };
        Some(sent(e.node, name, "animation", &e.name))
    });
    let transitions = doc.transition_events().iter().filter_map(|e| {
        let name = match e.kind {
            TransitionEventKind::Run => "ontransitionrun",
            TransitionEventKind::Start => "ontransitionstart",
            TransitionEventKind::End => "ontransitionend",
            TransitionEventKind::Cancel => "ontransitioncancel",
            #[allow(unreachable_patterns)]
            _ => return None,
        };
        Some(sent(e.node, name, "property", &e.property))
    });
    animations.chain(transitions).collect()
}

pub(super) fn text(text: &str) -> Value {
    value(text.to_owned())
}

/// As the web names it in a `KeyboardEvent`'s `key`. Ctrl and Alt are the event's own fields.
pub(super) fn key_name(key: Key) -> &'static str {
    match key {
        Key::Tab => "Tab",
        Key::Enter => "Enter",
        Key::ContextMenu => "ContextMenu",
        Key::Space => " ",
        Key::Up => "ArrowUp",
        Key::Down => "ArrowDown",
        Key::Left | Key::WordLeft => "ArrowLeft",
        Key::Right | Key::WordRight => "ArrowRight",
        Key::Backspace | Key::BackspaceWord => "Backspace",
        Key::Delete | Key::DeleteWord => "Delete",
        Key::Home => "Home",
        Key::End => "End",
        Key::Escape => "Escape",
        Key::PageUp => "PageUp",
        Key::PageDown => "PageDown",
        Key::SelectAll => "a",
        Key::Copy => "c",
        Key::Cut => "x",
        Key::Paste => "v",
    }
}

pub(super) fn install(m: &mut Module) -> Result<(), ContextError> {
    m.ty::<Happening>()?;
    for name in FIELDS {
        m.field_function(&Protocol::GET, name, move |e: &Happening| e.field(name))?;
    }
    m.field_function(&Protocol::GET, "current_target", |e: &Happening| {
        e.0.at.get().map_or_else(|| value(()), |node| value(InPage(node)))
    })?;
    m.field_function(&Protocol::GET, "name", |e: &Happening| e.0.name.clone())?;
    m.field_function(&Protocol::GET, "shift", |e: &Happening| e.0.mods.shift)?;
    m.field_function(&Protocol::GET, "ctrl", |e: &Happening| e.0.mods.ctrl)?;
    m.field_function(&Protocol::GET, "alt", |e: &Happening| e.0.mods.alt)?;
    m.field_function(&Protocol::GET, "meta", |e: &Happening| e.0.mods.meta)?;
    m.associated_function("stop", |e: &Happening| e.0.stopped.set(true))?;
    for (webs, why) in [
        (
            "prevent_default",
            "there's no `prevent_default`: what an event does is done by the time a handler hears of it. A form is sent nowhere, \
             `e.stop()` keeps it from its `onsubmit`, and `navkeys=\"app\"` leaves the arrow keys to the app",
        ),
        ("stop_propagation", "there's no `stop_propagation`: it's `e.stop()`"),
    ] {
        m.associated_function(webs, move |_: &Happening| VmResult::<()>::panic(why))?;
    }
    Ok(())
}

pub(super) fn is_event(v: &Value) -> bool {
    v.borrow_ref::<Happening>().is_ok()
}
