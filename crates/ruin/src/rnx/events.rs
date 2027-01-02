//! What the player did, as the handlers of an element hear it: always as one object, whose fields are those of the web's
//! events. A handler may leave it out.

use std::cell::Cell;
use std::rc::Rc;

use ruin::document::{AnimationEventKind, Key, TransitionEventKind};
use ruin::{Document, Event, EventKind, Modifiers, NodeId, User};
use rune::runtime::Protocol;
use rune::{Any, ContextError, Module, Value};

use super::page::InPage;
use super::value::value;

/// The events of Ruin's own. `on:name` is for those an HTML component or the app gives a name.
pub(super) const NAMES: [&str; 27] = [
    "onclick",
    "oninput",
    "onsubmit",
    "onfocus",
    "onkeydown",
    "onpointerdown",
    "onpointermove",
    "onpointerup",
    "oncontextmenu",
    "onwheel",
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

/// Whether what's given as `name` is called, and isn't an attribute.
pub(super) fn is_handler(name: &str) -> bool {
    name.starts_with("on:") || name.starts_with("bind:") || NAMES.contains(&name)
}

/// The object that a handler is given. What the event doesn't have is `()`.
#[derive(Any, Clone)]
#[rune(item = ::ruin, name = Event)]
pub(super) struct Happening(Rc<Inner>);

struct Inner {
    name: String,
    fields: Vec<(&'static str, Value)>,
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
const FIELDS: [&str; 13] = [
    "target",
    "value",
    "checked",
    "x",
    "y",
    "dx",
    "dy",
    "key",
    "open",
    "dropped",
    "detail",
    "animation",
    "property",
];

impl Happening {
    pub fn new(name: &str, fields: Vec<(&'static str, Value)>, mods: Modifiers) -> Happening {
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

    pub fn is_at(&self, node: NodeId) {
        self.0.at.set(Some(node));
    }

    fn field(&self, name: &str) -> Value {
        let found = self.0.fields.iter().find(|(n, _)| *n == name);
        found.map_or_else(|| value(()), |(_, v)| v.clone())
    }
}

/// `event` as a handler hears it, or `None` for one that none can ask for.
pub(super) fn of(doc: &Document, event: &Event) -> Option<Sent> {
    let at = |x: f32, y: f32| vec![("x", value(f64::from(x))), ("y", value(f64::from(y)))];
    let (name, mut fields, bubbles) = match &event.kind {
        EventKind::Activated => ("onclick", vec![], true),
        EventKind::Edited => ("oninput", values(doc, event.node), true),
        EventKind::Submitted => ("onsubmit", values(doc, event.node), true),
        EventKind::Focused => ("onfocus", vec![], true),
        EventKind::Press { x, y } => ("onpointerdown", at(*x, *y), true),
        EventKind::Drag { x, y } => ("onpointermove", at(*x, *y), true),
        EventKind::Release => ("onpointerup", vec![], true),
        EventKind::DragStart => ("ondragstart", vec![], true),
        EventKind::DragEnter => ("ondragenter", vec![], true),
        EventKind::DragLeave => ("ondragleave", vec![], true),
        EventKind::Drop { x, y } => ("ondrop", at(*x, *y), true),
        EventKind::DragEnd { dropped } => ("ondragend", vec![("dropped", value(*dropped))], true),
        EventKind::Key { key, .. } => ("onkeydown", vec![("key", text(key_name(*key)))], true),
        EventKind::Text { text: typed, .. } => ("onkeydown", vec![("key", text(typed))], true),
        EventKind::ContextMenu { x, y, .. } => ("oncontextmenu", at(*x, *y), true),
        EventKind::Wheel { x, y, dx, dy } => {
            let mut fields = at(*x, *y);
            fields.push(("dx", value(f64::from(*dx))));
            fields.push(("dy", value(f64::from(*dy))));
            ("onwheel", fields, true)
        }
        EventKind::NavBlocked { toward } => ("onnavblocked", vec![("key", text(key_name(*toward)))], true),
        EventKind::Toggle { open } => ("ontoggle", vec![("open", value(*open))], false),
        EventKind::Cancel => ("oncancel", vec![], false),
        EventKind::Close => (
            "onclose",
            vec![("value", text(doc.dialog_return_value(event.node)))],
            false,
        ),
        EventKind::Custom { name, detail } => {
            let name = format!("on:{name}");
            let fields = vec![("detail", text(detail)), target(event.node)];
            return Some(Sent {
                user: event.user,
                node: event.node,
                happening: Happening::new(&name, fields, event.mods),
                name,
                bubbles: true,
            });
        }
        _ => return None,
    };
    fields.push(target(event.node));
    Some(Sent {
        user: event.user,
        node: event.node,
        name: name.to_owned(),
        happening: Happening::new(name, fields, event.mods),
        bubbles,
    })
}

/// The element that it happened to.
fn target(node: NodeId) -> (&'static str, Value) {
    ("target", value(InPage(node)))
}

/// The animations and transitions that got somewhere in the page's last update.
pub(super) fn of_motion(doc: &Document) -> Vec<Sent> {
    let sent = |node, name: &str, what, which: &str| Sent {
        user: User::FIRST,
        node,
        name: name.to_owned(),
        happening: Happening::new(name, vec![(what, text(which)), target(node)], Modifiers::NONE),
        bubbles: true,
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

/// What a control has: whether a checkbox is ticked, a slider's number, and a field's text.
fn values(doc: &Document, node: NodeId) -> Vec<(&'static str, Value)> {
    let said = doc.value(node).unwrap_or_default();
    let has = match said.parse::<f64>() {
        Ok(number) if matches!(doc.attr(node, "type"), Some("range" | "number")) => value(number),
        _ => text(said),
    };
    match doc.checked(node) {
        Some(on) => vec![("value", has), ("checked", value(on))],
        None => vec![("value", has)],
    }
}

fn text(text: &str) -> Value {
    value(text.to_owned())
}

/// As the web names it in a `KeyboardEvent`'s `key`. Ctrl and Alt are the event's own fields.
fn key_name(key: Key) -> &'static str {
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
    Ok(())
}

pub(super) fn is_event(v: &Value) -> bool {
    v.borrow_ref::<Happening>().is_ok()
}
