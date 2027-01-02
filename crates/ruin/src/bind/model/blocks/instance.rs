//! The caller owns the expressions projected into slots and event handlers.
//! This chain exists only while an instance is being compiled.
use std::cell::OnceCell;
use std::collections::BTreeSet;

use ruin_css::sort::Sort as _;

use super::*;
use crate::dom::markup::braces_start;

#[derive(Default)]
struct Content {
    nodes: Vec<NodeId>,
    used: Cell<bool>,
}

pub(in crate::bind::model) struct Instance {
    caller: Model,
    host: NodeId,
    definition: NodeId,
    slots: HashMap<String, Content>,
    events: RefCell<HashSet<String>>,
    /// The inputs that the template reads and the call doesn't give, for the spelling of those it gives.
    pub(super) wanted: RefCell<BTreeSet<String>>,
    frontend: bool,
    /// Its own values, once the template's `state` is read.
    pub(super) own: OnceCell<Rc<Own>>,
    pub(super) inspecting: Option<Box<RefCell<ComponentInfo>>>,
}

impl Instance {
    /// An input read by a nested template is supplied by the outer caller.
    pub(in crate::bind::model) fn host(&self) -> NodeId {
        let mut outer = self;
        while let Some(parent) = outer.caller.component.as_deref() {
            outer = parent;
        }
        outer.host
    }

    /// Where the component is used, and the model there.
    pub(in crate::bind::model) fn call(&self) -> NodeId {
        self.host
    }

    pub(in crate::bind::model) fn caller(&self) -> &Model {
        &self.caller
    }

    pub(super) fn frontend(caller: &Model, host: NodeId, definition: NodeId, slots: &[&str]) -> Self {
        Self {
            caller: caller.clone(),
            host,
            definition,
            slots: slots.iter().map(|&name| (name.into(), Content::default())).collect(),
            events: RefCell::default(),
            wanted: RefCell::default(),
            frontend: true,
            own: OnceCell::new(),
            inspecting: None,
        }
    }

    /// Notes that the template reads `name`, which its call doesn't give. Gives back the call.
    pub(super) fn not_given(&self, name: &str) -> NodeId {
        if !self.wanted.borrow().contains(name) {
            self.wanted.borrow_mut().insert(name.to_owned());
        }
        self.host
    }

    pub(super) fn emitted(&self) -> HashSet<String> {
        self.events.take()
    }

    pub(super) fn new(caller: &Model, doc: &Document, host: NodeId, definition: NodeId) -> Result<Self, String> {
        // Only a call in the definition can recurse. A card in the caller's
        // slot may itself be a card, even several levels down.
        let mut outer = caller.component.as_deref();
        while let Some(c) = outer {
            if c.definition == definition {
                return Err(format!("recursive template `{}`", tag(doc, host)));
            }
            outer = c.caller.component.as_deref();
        }
        let mut slots = HashMap::<String, Content>::new();
        for child in doc.tree().children(host) {
            let name = doc.attr(child, "slot").unwrap_or_default();
            if braces_start(name).is_some() {
                return Err("a slot assignment needs a fixed name".into());
            }
            slots.entry(name.into()).or_default().nodes.push(child);
        }
        // Indenting named children doesn't fill the default slot.
        slots.retain(|_, group| {
            group
                .nodes
                .iter()
                .any(|&n| doc.tree().node(n).text().is_none_or(|text| !text.trim().is_empty()))
        });
        Ok(Self {
            caller: caller.clone(),
            host,
            definition,
            slots,
            events: RefCell::default(),
            wanted: RefCell::default(),
            frontend: false,
            own: OnceCell::new(),
            inspecting: None,
        })
    }

    pub(super) fn check_slots(&self, doc: &Document, errors: &mut Vec<BindError>) {
        let mut unused: Vec<_> = self.slots.iter().filter(|(_, group)| !group.used.get()).collect();
        unused.order_by_key(|(name, _)| *name);
        for (name, group) in unused {
            let missing = if name.is_empty() {
                "a default `<slot>`".to_string()
            } else {
                format!("a slot named `{name}`")
            };
            errors.push(BindError::at(
                doc,
                group.nodes.first().copied().unwrap_or(self.host),
                format!("`<{}>` needs {missing} for this content", tag(doc, self.host)),
            ));
        }
    }

    pub(in crate::bind::model) fn emits(&self, name: &str) -> bool {
        self.events.borrow().contains(name)
    }

    fn event_name(args: &[Expr]) -> Result<&str, String> {
        let [Expr::Lit(Value::Str(event)), ..] = args else {
            return Err("write `emit('equip')` with a literal event name".into());
        };
        if args.len() > 2 {
            return Err("pass at most one payload, as in `emit('equip', item.id)`".into());
        };
        if !event.starts_with(|c: char| c.is_ascii_lowercase())
            || !event
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'-' | b'_'))
        {
            return Err("use a lowercase event name such as `equip` or `item-picked`".into());
        }
        Ok(event)
    }

    fn declare(&self, event: &str, args: &[Expr]) -> bool {
        if let Some(info) = &self.inspecting
            && args.len() == 2
        {
            info.borrow_mut().payloads.push(event.to_owned());
        }
        self.events.borrow_mut().insert(event.to_owned())
    }

    // Replacing a fallback removes its controls, but their events remain part
    // of the component's interface. Follow literal forwarding declarations
    // without binding a listener or evaluating the caller's arguments.
    pub(super) fn fallback_event(&self, doc: &Document, handler: &str) {
        if let Ok(Some(field)) = markup::next(handler)
            && field.open == 0
            && field.end == handler.len()
            && let Ok(steps) = expr::steps(field.body, &Cell::new(0))
        {
            for step in steps {
                if let expr::Step::Call(Expr::App { name, args, .. }) = step
                    && name == "emit"
                    && let Ok(event) = Self::event_name(&args)
                    && self.declare(event, &args)
                    && let Some(parent) = &self.caller.component
                    && let Some(next) = doc.attr(self.host, &format!("on:{event}"))
                {
                    parent.fallback_event(doc, next);
                }
            }
        }
    }

    // Resolve the listener at bind time. The ordinary trigger still supplies
    // the live row, so reordering cannot change which item gets the action.
    pub(in crate::bind::model) fn forward(
        &self,
        doc: &Document,
        trigger: &str,
        args: &[Expr],
        scope: Option<&Scope>,
    ) -> Result<Vec<Rc<Calls>>, String> {
        let event = Self::event_name(args)?;
        self.declare(event, args);
        if self.frontend {
            // A private handler, unreachable by a markup identifier. No front end
            // value or callback ever becomes a string for the parser to evaluate.
            return Ok(vec![Rc::new(Calls {
                event: trigger.into(),
                does: Does::Call(library::EMIT.into()),
                args: args.to_vec(),
            })]);
        }
        let Some(handler) = doc.attr(self.host, &format!("on:{event}")) else {
            return Ok(vec![]);
        };
        let field = markup::next(handler)?
            .filter(|s| s.open == 0 && s.end == handler.len())
            .ok_or_else(|| format!("give `on:{event}` one call in double braces"))?;
        let left = &self.caller.shared.passed_on;
        left.set(left.get().checked_sub(1).ok_or_else(|| {
            format!(
                "components pass events on more than {MOST_PASSED_ON} times here: one that passes an event on twice \
                 doubles it for those in it"
            )
        })?);
        let mut caller = self.caller.clone();
        if let Some(payload) = args.get(1) {
            // Keep the emitter's lexical loop level even across a chain of listeners.
            let event = ("$event".into(), Input::new(payload.clone()));
            caller.props = Some(Rc::new(Names::new(caller.props.take(), [event])));
        }
        caller
            .calls(doc, self.host, trigger, field.body, scope)
            .map_err(|why| format!("on:{event} at {}: {why}", doc.written_at(self.host).unwrap_or_default()))
    }
}

impl Compiler<'_> {
    fn slot(&self, filled: bool, body: Vec<Part>) -> Vec<Part> {
        if self.changing_slots {
            vec![Part::Slot { filled, body }]
        } else {
            body
        }
    }

    pub(super) fn project(&mut self, model: &Model, n: NodeId, scope: Option<&Scope>) -> Body {
        let doc = self.doc;
        let Some(instance) = &model.component else {
            return Err(BindError::at(doc, n, "put `<slot>` inside a component template"));
        };
        let name = doc.attr(n, "name").unwrap_or_default();
        if braces_start(name).is_some() {
            return Err(BindError::at(doc, n, "a slot needs a fixed name"));
        }
        if let Some(info) = &instance.inspecting {
            info.borrow_mut().slots.push(name.to_owned());
        }
        let Some(group) = instance.slots.get(name) else {
            let fallback = self.children(model, n, scope)?;
            return Ok(self.slot(false, fallback));
        };
        group.used.set(true);
        if instance.frontend {
            model.fallback_names(doc, n);
            return Ok(self.slot(true, vec![Part::Project(name.into())]));
        }
        let mut tokens = Vec::new();
        for &child in &group.nodes {
            tokenize(doc, child, &mut tokens);
        }
        let content = self.sequence(&instance.caller, &mut &tokens[..], scope, 0)?;
        if empty(&content) {
            // An empty slot forwarded by another component supplied nothing.
            let fallback = self.children(model, n, scope)?;
            return Ok(self.slot(false, fallback));
        }
        model.fallback_names(doc, n);
        Ok(self.slot(true, content))
    }
}

fn empty(parts: &[Part]) -> bool {
    // A forwarded slot can disappear after the wrapper's children were
    // collected. Its surrounding indentation still isn't slot content.
    parts.iter().all(|part| match part {
        Part::Slot { body, .. } => empty(body),
        Part::Node(spec) => matches!(&spec.kind, NodeKind::Text(text) if text.trim().is_empty()),
        _ => false,
    })
}
